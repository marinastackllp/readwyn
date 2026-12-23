export const BAY = {
  width: 0.9,
  height: 2.2,
  depth: 0.32,
  shelves: 7,
  plinth: 0.08,
  pitch: 0.3,
  board: 0.02,
  side: 0.02,
  back: 0.01,
};

export const shelfY = (i) => BAY.plinth + i * BAY.pitch;
export const SHELF_LENGTH = BAY.width - 2 * BAY.side;
export const USABLE = BAY.width - 2 * BAY.side - 0.01;
export const FILL = 0.86;
