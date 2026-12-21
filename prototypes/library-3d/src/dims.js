// The sizes of a bay, without three.js, so that the plans of the spaces run in Node too.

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

// The top surface of shelf i (0 is the lowest).
export const shelfY = (i) => BAY.plinth + i * BAY.pitch;
// The length of one shelf between the side panels.
export const SHELF_LENGTH = BAY.width - 2 * BAY.side;
// The length that books can take on one shelf.
export const USABLE = BAY.width - 2 * BAY.side - 0.01;
// The books fill about 86 % of each shelf.
export const FILL = 0.86;
