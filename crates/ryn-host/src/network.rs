use std::sync::Arc;

use ryn_api::ApiError;
use ryn_http::{HttpClient, UreqClient};

/// The client of the app sends https only. Only a developer knob gives an address on plain http: a
/// test copy of a file of the server.
pub fn client_for(app: Arc<dyn HttpClient>, url: &str) -> Arc<dyn HttpClient> {
    let plain = url
        .get(..7)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("http://"));
    if plain {
        Arc::new(UreqClient::allowing_plain_http())
    } else {
        app
    }
}

pub fn net_fault(fault: ryn_http::NetFault) -> ryn_api::fault::Fault {
    use ryn_api::fault::Fault;
    match fault {
        ryn_http::NetFault::Lost => Fault::NetworkLost,
        ryn_http::NetFault::Slow => Fault::NetworkSlow,
        ryn_http::NetFault::NoName => Fault::NetworkOffline,
        ryn_http::NetFault::Portal => Fault::NetworkPortal,
    }
}

/// The kind is `Other`: the server answered the call, so a client keeps its connection.
pub fn web_fault_error(fault: ryn_http::NetFault) -> ApiError {
    ApiError::other(net_fault(fault).message())
}
