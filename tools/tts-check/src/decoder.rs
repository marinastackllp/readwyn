//! The text decoder of Whisper, one token at a time, with a cache of the keys and the
//! values of the self-attention.
//!
//! candle's `TextDecoder` reads every token of the text again at each step. On the CPU of
//! a work container that took about 1.6 s a token (2026-12-14), five times the time of the
//! encoder for a window of 30 s. This decoder computes each layer for the new token only.
//! The weights and the arithmetic are those of candle's decoder (OpenAI's
//! `whisper/model.py`): pre-norm blocks of self-attention, cross-attention, and an MLP with
//! GELU, the scale `d_head^-0.25` on the queries and on the keys.

use candle_core::{D, Device, Module, Tensor};
use candle_nn::{Embedding, LayerNorm, Linear, VarBuilder};
use candle_transformers::models::whisper::Config;

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

struct Attention {
    query: Linear,
    key: Linear,
    value: Linear,
    out: Linear,
}

impl Attention {
    fn load(n: usize, vb: VarBuilder) -> candle_core::Result<Attention> {
        Ok(Attention {
            query: candle_nn::linear(n, n, vb.pp("q_proj"))?,
            key: candle_nn::linear_no_bias(n, n, vb.pp("k_proj"))?,
            value: candle_nn::linear(n, n, vb.pp("v_proj"))?,
            out: candle_nn::linear(n, n, vb.pp("out_proj"))?,
        })
    }
}

struct Block {
    attn: Attention,
    attn_ln: LayerNorm,
    cross: Attention,
    cross_ln: LayerNorm,
    fc1: Linear,
    fc2: Linear,
    mlp_ln: LayerNorm,
}

fn layer_norm(n: usize, vb: VarBuilder) -> candle_core::Result<LayerNorm> {
    Ok(LayerNorm::new(
        vb.get(n, "weight")?,
        vb.get(n, "bias")?,
        1e-5,
    ))
}

pub struct Decoder {
    embed: Embedding,
    positions: Tensor,
    blocks: Vec<Block>,
    ln: LayerNorm,
    heads: usize,
    /// The keys (scaled and transposed: `(1, heads, d_head, frames)`) and the values
    /// (`(1, heads, frames, d_head)`) of the cross-attention of each block, for the
    /// features of the window.
    cross_kv: Vec<(Tensor, Tensor)>,
    /// The keys (scaled) and the values of the self-attention of each block, for the
    /// tokens so far: `(1, heads, tokens, d_head)`.
    self_kv: Vec<Option<(Tensor, Tensor)>>,
    /// The count of the tokens so far.
    len: usize,
}

impl Decoder {
    /// The decoder of the weights `vb` (the root of the model file).
    pub fn load(vb: &VarBuilder, cfg: &Config) -> Result<Decoder, String> {
        let vb = vb.pp("model.decoder");
        let n = cfg.d_model;
        let blocks = (0..cfg.decoder_layers)
            .map(|i| {
                let vb = vb.pp(format!("layers.{i}"));
                Ok(Block {
                    attn: Attention::load(n, vb.pp("self_attn"))?,
                    attn_ln: layer_norm(n, vb.pp("self_attn_layer_norm"))?,
                    cross: Attention::load(n, vb.pp("encoder_attn"))?,
                    cross_ln: layer_norm(n, vb.pp("encoder_attn_layer_norm"))?,
                    fc1: candle_nn::linear(n, 4 * n, vb.pp("fc1"))?,
                    fc2: candle_nn::linear(4 * n, n, vb.pp("fc2"))?,
                    mlp_ln: layer_norm(n, vb.pp("final_layer_norm"))?,
                })
            })
            .collect::<candle_core::Result<Vec<_>>>()
            .map_err(err)?;
        Ok(Decoder {
            embed: candle_nn::embedding(cfg.vocab_size, n, vb.pp("embed_tokens")).map_err(err)?,
            positions: vb
                .get((cfg.max_target_positions, n), "embed_positions.weight")
                .map_err(err)?,
            ln: layer_norm(n, vb.pp("layer_norm")).map_err(err)?,
            heads: cfg.decoder_attention_heads,
            cross_kv: Vec::new(),
            self_kv: vec![None; blocks.len()],
            blocks,
            len: 0,
        })
    }

    /// `(1, t, n)` as `(1, heads, t, d_head)`.
    fn heads(&self, x: &Tensor) -> candle_core::Result<Tensor> {
        let (b, t, n) = x.dims3()?;
        x.reshape((b, t, self.heads, n / self.heads))?
            .transpose(1, 2)?
            .contiguous()
    }

    /// Starts a window: the keys and the values of the cross-attention for `features`
    /// (`(1, frames, n)`), and no token yet.
    pub fn start(&mut self, features: &Tensor) -> Result<(), String> {
        let n = features.dim(D::Minus1).map_err(err)?;
        let scale = ((n / self.heads) as f64).powf(-0.25);
        let mut cross = Vec::with_capacity(self.blocks.len());
        for block in &self.blocks {
            let k = self
                .heads(&block.cross.key.forward(features).map_err(err)?)
                .and_then(|k| k * scale)
                .and_then(|k| k.transpose(2, 3))
                .and_then(|k| k.contiguous())
                .map_err(err)?;
            let v = self
                .heads(&block.cross.value.forward(features).map_err(err)?)
                .map_err(err)?;
            cross.push((k, v));
        }
        self.cross_kv = cross;
        self.self_kv = vec![None; self.blocks.len()];
        self.len = 0;
        Ok(())
    }

    /// The hidden state after `token`, the next token of the window: `(1, 1, n)`.
    pub fn step(&mut self, token: u32, device: &Device) -> Result<Tensor, String> {
        self.step_inner(token, device).map_err(err)
    }

    fn step_inner(&mut self, token: u32, device: &Device) -> candle_core::Result<Tensor> {
        let input = Tensor::new(&[token], device)?.unsqueeze(0)?;
        let position = self.positions.narrow(0, self.len, 1)?;
        let mut x = self.embed.forward(&input)?.broadcast_add(&position)?;
        let n = x.dim(D::Minus1)?;
        let scale = ((n / self.heads) as f64).powf(-0.25);
        for i in 0..self.blocks.len() {
            let block = &self.blocks[i];
            // Self-attention over the tokens so far and this one.
            let h = block.attn_ln.forward(&x)?;
            let q = (self.heads(&block.attn.query.forward(&h)?)? * scale)?;
            let k = (self.heads(&block.attn.key.forward(&h)?)? * scale)?;
            let v = self.heads(&block.attn.value.forward(&h)?)?;
            let (k, v) = match &self.self_kv[i] {
                Some((pk, pv)) => (Tensor::cat(&[pk, &k], 2)?, Tensor::cat(&[pv, &v], 2)?),
                None => (k, v),
            };
            let attended = attend(&q, &k.transpose(2, 3)?.contiguous()?, &v)?;
            self.self_kv[i] = Some((k, v));
            let block = &self.blocks[i];
            x = (x + block.attn.out.forward(&attended)?)?;
            // Cross-attention over the features of the window.
            let h = block.cross_ln.forward(&x)?;
            let q = (self.heads(&block.cross.query.forward(&h)?)? * scale)?;
            let (k, v) = &self.cross_kv[i];
            let attended = attend(&q, k, v)?;
            x = (x + block.cross.out.forward(&attended)?)?;
            // The MLP.
            let h = block.mlp_ln.forward(&x)?;
            x = (&x + block.fc2.forward(&block.fc1.forward(&h)?.gelu()?)?)?;
        }
        self.len += 1;
        self.ln.forward(&x)
    }
}

/// The attention of the queries `q` (`(1, heads, t_q, d_head)`, scaled) over the keys
/// `kt` (`(1, heads, d_head, t)`, scaled) and the values `v` (`(1, heads, t, d_head)`):
/// `(1, t_q, n)`.
fn attend(q: &Tensor, kt: &Tensor, v: &Tensor) -> candle_core::Result<Tensor> {
    let w = candle_nn::ops::softmax_last_dim(&q.matmul(kt)?)?;
    w.matmul(v)?.transpose(1, 2)?.flatten_from(2)
}
