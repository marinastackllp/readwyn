// The generator of the 10,000 books of the grand hall. It is deterministic: the same seed
// gives the same books. The word lists and the mix of genres are made for this prototype.

import { makeRng } from './rng.js';
import { GENRES } from './genres.js';

const GIVEN = [
  'Anna', 'Ben', 'Clara', 'David', 'Elena', 'Felix', 'Grace', 'Henrik', 'Ingrid', 'Jonas',
  'Kira', 'Leo', 'Maya', 'Nils', 'Olivia', 'Paul', 'Rosa', 'Samuel', 'Tove', 'Ulrich',
  'Vera', 'Walter', 'Yara', 'Zoe', 'Amara', 'Bilal', 'Chiara', 'Dmitri', 'Esther', 'Farid',
  'Greta', 'Hugo', 'Isabel', 'Jamal', 'Kenji', 'Lena', 'Mateo', 'Nadia', 'Omar', 'Priya',
  'Quentin', 'Rania', 'Sofia', 'Tariq', 'Ursula', 'Viktor', 'Wen', 'Ximena', 'Yusuf', 'Zainab',
  'Aiko', 'Bruno', 'Celeste', 'Diego', 'Elif', 'Frida', 'Gabriel', 'Hana', 'Ivan', 'Julia',
  'Kai', 'Lucia', 'Marcus', 'Noor', 'Oskar', 'Petra', 'Ravi', 'Sana', 'Thomas', 'Uma',
  'Valentina', 'William', 'Xavier', 'Yuki', 'Zara', 'Alice', 'Bernard', 'Camille', 'Daniel', 'Eva',
  'Francis', 'Gemma', 'Harriet', 'Isaac', 'Joan', 'Karl', 'Louise', 'Martin', 'Nora', 'Owen',
  'Philippa', 'Ruth', 'Simon', 'Teresa', 'Victor', 'Wanda', 'Arjun', 'Mei', 'Kofi', 'Ines',
  'Sven', 'Astrid', 'Mikael', 'Leila', 'Hamid', 'Chloe', 'Rafael', 'Signe', 'Tomas', 'Adaeze',
];

const SURNAMES = [
  'Abara', 'Adler', 'Albrecht', 'Almeida', 'Andersen', 'Arnaud', 'Asante', 'Bakker', 'Barros', 'Becker',
  'Bell', 'Berg', 'Bianchi', 'Blom', 'Brandt', 'Brennan', 'Byrne', 'Calder', 'Carvalho', 'Castell',
  'Chandra', 'Chen', 'Cole', 'Costa', 'Dahl', 'Dalton', 'Delacroix', 'Desai', 'Diaz', 'Dorsey',
  'Dumont', 'Eklund', 'Ellis', 'Engel', 'Esposito', 'Falk', 'Farrow', 'Fernandes', 'Fischer', 'Flores',
  'Foster', 'Fujita', 'Galloway', 'Garcia', 'Gerber', 'Grant', 'Greer', 'Gupta', 'Haas', 'Hale',
  'Hansen', 'Harlow', 'Hayes', 'Holm', 'Horvath', 'Hughes', 'Ibarra', 'Ikeda', 'Ito', 'Iversen',
  'Jansen', 'Jaramillo', 'Jensen', 'Joshi', 'Kahn', 'Kane', 'Karlsson', 'Kato', 'Keller', 'Kemp',
  'Khan', 'Kim', 'Klein', 'Kowalski', 'Kruger', 'Lang', 'Larsen', 'Laurent', 'Lee', 'Lind',
  'Lopez', 'Lund', 'Maddox', 'Marsh', 'Martel', 'Mason', 'Mehta', 'Mendes', 'Meyer', 'Moreau',
  'Morris', 'Mueller', 'Murphy', 'Nakamura', 'Navarro', 'Nielsen', 'Novak', 'Nyberg', 'Obi', 'Okafor',
  'Olsen', 'Ortega', 'Osei', 'Park', 'Parish', 'Pereira', 'Petrov', 'Pike', 'Quinn', 'Rahman',
  'Ramos', 'Reed', 'Reyes', 'Rios', 'Rossi', 'Roth', 'Russo', 'Sato', 'Schmidt', 'Shah',
  'Silva', 'Singh', 'Sjoberg', 'Sorensen', 'Stone', 'Strand', 'Suzuki', 'Tamura', 'Tan', 'Thorne',
  'Torres', 'Ueda', 'Ulrich', 'Valdez', 'Vance', 'Varga', 'Vega', 'Vogel', 'Wagner', 'Walsh',
  'Ward', 'Weber', 'West', 'Whitlock', 'Wolfe', 'Wong', 'Yamada', 'Yilmaz', 'Young', 'Zeller',
  'Zhang', 'Zielinski', 'Aalto', 'Bjork', 'Crane', 'Draper', 'Everly', 'Frost', 'Gale', 'Hollis',
  'Ingram', 'Juno', 'Kestrel', 'Lowell', 'Mercer', 'North', 'Oakes', 'Penrose', 'Rowe', 'Sterling',
  'Tate', 'Underwood', 'Vale', 'Winslow', 'Yates', 'Ashby', 'Blackwood', 'Corbin', 'Devlin', 'Ember',
];

const NOUN = [
  'House', 'River', 'Garden', 'Winter', 'Summer', 'Light', 'Silence', 'Island', 'Harbour', 'Orchard',
  'Lantern', 'Mirror', 'Letter', 'Bridge', 'Shore', 'Field', 'Forest', 'Window', 'Map', 'Tide',
  'Storm', 'Night', 'Morning', 'Daughter', 'Son', 'Sister', 'Stranger', 'Widow', 'Painter', 'Keeper',
  'Clockmaker', 'Cartographer', 'Archive', 'Promise', 'Return', 'Season', 'Voyage', 'Distance', 'Shadow', 'Snow',
  'Salt', 'Glass', 'Stone', 'Feather', 'Thread', 'Bell', 'Valley', 'Coast', 'Mountain', 'Lake',
  'Hours', 'Years', 'Rooms', 'Songs', 'Names', 'Waves', 'Ashes', 'Embers', 'Echoes', 'Lights',
];
const ADJ = [
  'Quiet', 'Last', 'Long', 'Small', 'Hidden', 'Lost', 'Golden', 'Silver', 'Northern', 'Distant',
  'Bright', 'Pale', 'Broken', 'Secret', 'Second', 'Final', 'Little', 'Burning', 'Frozen', 'Gentle',
  'Wild', 'Empty', 'Deep', 'Late', 'Early', 'Blue', 'Green', 'Red', 'White', 'Black',
  'Honest', 'Strange', 'Patient', 'Restless', 'Unfinished', 'Borrowed', 'Familiar', 'Ordinary',
];
const PLACE = [
  'Varnholm', 'Ellisport', 'Marrowgate', 'Saltmere', 'Kestwick', 'Old Harrow', 'Bellmoor', 'Lindqvist Bay',
  'Asterfell', 'Coldwater', 'Ravensby', 'Thornbury', 'Hollowmere', 'Westerloe', 'Fenwick', 'Arden Vale',
  'Calloway Street', 'the Lagoon', 'the Dunes', 'the Old Quarter', 'the Northern Line', 'the Fjord',
  'Larkspur Lane', 'Quayside', 'the Marsh', 'Brightwater', 'Ostrava Road', 'the Cape',
];
const SCI_NOUN = [
  'Signal', 'Orbit', 'Station', 'Engine', 'Colony', 'Horizon', 'Machine', 'Array', 'Singularity', 'Drift',
  'Protocol', 'Vector', 'Relay', 'Lattice', 'Cascade', 'Meridian', 'Eclipse', 'Frontier', 'Archive', 'Pulse',
];
const SCI_ADJ = ['Silent', 'Infinite', 'Red', 'Hollow', 'Quantum', 'Last', 'Dark', 'Iron', 'Outer', 'Glass', 'Cold', 'Long'];
const FANT_NOUN = [
  'Crown', 'Throne', 'Blade', 'Dragon', 'Oath', 'Citadel', 'Witch', 'King', 'Queen', 'Wolf',
  'Raven', 'Tower', 'Sorcerer', 'Heir', 'Storm', 'Shield', 'Rune', 'Gate', 'Serpent', 'Spear',
];
const FANT_PLACE = [
  'Aldmoor', 'Varethis', 'the Ashen Wastes', 'Kel Doran', 'the Shattered Isles', 'Eldermere', 'Mornhal',
  'the Silver Reach', 'Dunvale', 'Thal Avon', 'the Ember Coast', 'Ironhold', 'Sunspire', 'Vael',
];
const CRIME = ['Murders', 'Affair', 'Inquiry', 'Disappearance', 'Verdict', 'Alibi', 'Witness', 'Confession', 'Case'];
const MYTH = ['Gods', 'Titans', 'Heroes', 'Oracles', 'Giants', 'Muses', 'Furies', 'Nymphs', 'Kings', 'Monsters'];
const MYTH_PLACE = ['Olympus', 'Asgard', 'Avalon', 'Ithaca', 'Babylon', 'the Underworld', 'the Nile', 'Atlantis', 'Uruk', 'Tír na nÓg'];

const TOPICS = {
  'Biography & memoir': {
    head: ['A Life', 'Notes from a Kitchen Table', 'The Years Between', 'Letters Home', 'Field Notes', 'A Memoir', 'Diaries', 'My Father’s House', 'Coming Home', 'An Unlikely Life', 'The Long Way Round'],
    sub: ['A Memoir', 'A Life in Letters', 'Diaries 1962–1979', 'A Biography', 'Collected Letters', 'Recollections'],
  },
  History: {
    head: ['The Silk Roads', 'Empires of Salt', 'The Long Century', 'The Hanseatic League', 'The Great Plague', 'The Age of Sail', 'Iron and Steam', 'The Last Emperors', 'The Northern Crusades', 'Rivers of Empire', 'The Cartographers', 'The Fall of Byzantium', 'The Printing Press', 'The Grain Trade', 'Ports of Call'],
    sub: ['A History', 'A New History', 'How the World Changed', 'The Untold Story', 'A Global History', '1450–1650', 'Rise and Fall'],
  },
  'Science & technology': {
    head: ['The Hidden Cell', 'Deep Time', 'The Quantum Garden', 'Origins', 'The Code Breakers', 'Small Machines', 'The Living Planet', 'Light Years', 'The Inner Ocean', 'The Restless Atom', 'Clockwork Universe', 'The Gene Library', 'Thinking Machines'],
    sub: ['A Natural History', 'How It Works', 'The Science of Everything', 'A Short Guide', 'An Introduction', 'A Field Guide'],
  },
  'Mind & health': {
    head: ['The Calm Mind', 'Rest', 'Habits of Attention', 'The Body Keeps Time', 'Slow Mornings', 'The Thinking Brain', 'Sleep Well', 'Quiet Strength', 'The Kind Mind', 'Breathe', 'The Long Walk'],
    sub: ['How to Live Better', 'A Practical Guide', 'The New Science of Wellbeing', 'Small Steps', 'Notes on Recovery'],
  },
  'Philosophy & religion': {
    head: ['On Kindness', 'The Examined Life', 'Meditations on Time', 'The Good Question', 'Faith and Reason', 'The Art of Doubt', 'Being and Waiting', 'The Stoic Year', 'Paths to the Sacred', 'On Freedom'],
    sub: ['Essays', 'A Short Introduction', 'Collected Lectures', 'A Reader', 'Dialogues'],
  },
  'Society & politics': {
    head: ['The New Town', 'Unequal Cities', 'The Divided Street', 'Who Decides', 'The Price of Bread', 'Common Ground', 'The Quiet Crime', 'Borders', 'The Missing Witness', 'Public Goods', 'The Cold Case'],
    sub: ['Power and the People', 'A True Story', 'Why It Matters', 'An Investigation', 'The Economics of Daily Life'],
  },
  'Business & money': {
    head: ['The Lean Year', 'Small Bets', 'Compound Interest', 'The Long Game', 'Built to Last', 'Simple Money', 'The Patient Investor', 'Make It Work', 'The Craft of Leading', 'Ten Rules for Founders'],
    sub: ['A Practical Guide', 'Lessons from the Field', 'How Companies Grow', 'Money Made Simple'],
  },
  'Arts & culture': {
    head: ['Ways of Listening', 'The Painted Room', 'Light and Line', 'Notes on Cinema', 'The Jazz Age', 'Small Pleasures', 'Essays on Looking', 'The Modern House', 'Colour', 'The Craft of Writing', 'Silent Film'],
    sub: ['Essays', 'A History of Design', 'Selected Writings', 'On Art and Life', 'A Visual History'],
  },
  'Travel & places': {
    head: ['North of Everywhere', 'The Slow Train', 'Islands', 'Walking the Coast', 'A Year in the Hills', 'The Lagoon City', 'Across the Steppe', 'The Long Road South', 'Fjords', 'Desert Light'],
    sub: ['Travels', 'A Journey', 'Notes from the Road', 'A Guide', 'On Foot'],
  },
  'Home, food & hobbies': {
    head: ['Bread', 'The Kitchen Garden', 'Simple Suppers', 'Knitting in the Round', 'The Home Workshop', 'Ferment', 'Soup Season', 'Small Spaces', 'Baking Day', 'The Allotment', 'Woodwork'],
    sub: ['Recipes', 'A Cookbook', 'Projects for Every Season', 'A Beginner’s Guide', 'At Home'],
  },
  'Reference & learning': {
    head: ['The Concise Dictionary', 'A Grammar of Style', 'The World Atlas', 'Latin for Beginners', 'The Pocket Thesaurus', 'Basic Mathematics', 'Teach Yourself Swedish', 'A Field Guide to Birds', 'The Reader’s Encyclopedia'],
    sub: ['Second Edition', 'Revised', 'Third Edition', 'A Handbook', 'Complete Course'],
  },
};

// The mix of genres, in books out of about 10,000.
const GENRE_PROFILE = {
  'Literary fiction': { n: 1450, era: [1975, 30], pages: [330, 0.35], series: 0.04, prolific: 1.0, formats: { trade: 5, hardcover: 3, mass: 1, pocket: 1 } },
  'Historical fiction': { n: 470, era: [1995, 20], pages: [410, 0.3], series: 0.25, prolific: 1.2, formats: { trade: 5, hardcover: 3, mass: 2 } },
  'Mystery & thriller': { n: 1050, era: [1998, 22], pages: [370, 0.25], series: 0.55, prolific: 1.8, formats: { mass: 5, trade: 4, hardcover: 2 } },
  Romance: { n: 520, era: [2008, 12], pages: [360, 0.22], series: 0.45, prolific: 1.8, formats: { mass: 5, trade: 5 } },
  'Myth & legend': { n: 120, era: [2005, 20], pages: [360, 0.3], series: 0.1, prolific: 1.0, formats: { hardcover: 3, trade: 4 } },
  'Science fiction': { n: 900, era: [1988, 25], pages: [380, 0.3], series: 0.5, prolific: 1.6, formats: { mass: 4, trade: 5, hardcover: 2 } },
  Fantasy: { n: 1050, era: [2005, 15], pages: [520, 0.35], series: 0.7, prolific: 1.7, formats: { trade: 5, mass: 3, hardcover: 3 } },
  Horror: { n: 300, era: [1995, 22], pages: [360, 0.3], series: 0.15, prolific: 1.4, formats: { mass: 4, trade: 4, hardcover: 1 } },
  'Young adult': { n: 460, era: [2012, 8], pages: [380, 0.25], series: 0.6, prolific: 1.4, formats: { trade: 4, hardcover: 4 } },
  "Children's": { n: 260, era: [2000, 25], pages: [140, 0.6], series: 0.35, prolific: 1.4, formats: { picture: 3, trade: 3, hardcover: 2 } },
  Poetry: { n: 190, era: [1980, 35], pages: [110, 0.4], series: 0.0, prolific: 1.1, formats: { pocket: 4, trade: 4, hardcover: 1 } },
  Drama: { n: 100, era: [1960, 40], pages: [140, 0.35], series: 0.0, prolific: 1.1, formats: { pocket: 5, trade: 3 } },
  'Comics & graphic novels': { n: 250, era: [2010, 12], pages: [180, 0.35], series: 0.5, prolific: 1.3, formats: { comic: 8, hardcover: 1 } },
  Manga: { n: 400, era: [2012, 8], pages: [190, 0.12], series: 0.95, prolific: 2.6, formats: { manga: 1 } },
  'Biography & memoir': { n: 400, era: [2005, 18], pages: [380, 0.3], series: 0.0, prolific: 1.0, formats: { trade: 5, hardcover: 4 } },
  History: { n: 430, era: [2005, 18], pages: [470, 0.3], series: 0.05, prolific: 1.1, formats: { trade: 4, hardcover: 5 } },
  'Science & technology': { n: 320, era: [2010, 12], pages: [340, 0.3], series: 0.0, prolific: 1.1, formats: { trade: 5, hardcover: 4 } },
  'Mind & health': { n: 280, era: [2014, 8], pages: [290, 0.25], series: 0.0, prolific: 1.1, formats: { trade: 5, hardcover: 3 } },
  'Philosophy & religion': { n: 240, era: [1990, 35], pages: [300, 0.35], series: 0.0, prolific: 1.1, formats: { pocket: 2, trade: 5, hardcover: 2 } },
  'Society & politics': { n: 290, era: [2012, 10], pages: [330, 0.25], series: 0.0, prolific: 1.0, formats: { trade: 5, hardcover: 4 } },
  'Business & money': { n: 150, era: [2012, 9], pages: [280, 0.25], series: 0.0, prolific: 1.0, formats: { trade: 4, hardcover: 5 } },
  'Arts & culture': { n: 200, era: [2005, 18], pages: [300, 0.4], series: 0.0, prolific: 1.0, formats: { trade: 4, hardcover: 3, large: 2 } },
  'Travel & places': { n: 120, era: [2008, 14], pages: [300, 0.3], series: 0.0, prolific: 1.0, formats: { trade: 6, hardcover: 2 } },
  'Home, food & hobbies': { n: 150, era: [2012, 10], pages: [260, 0.3], series: 0.0, prolific: 1.0, formats: { large: 4, hardcover: 4, trade: 2 } },
  'Reference & learning': { n: 100, era: [2000, 20], pages: [520, 0.4], series: 0.0, prolific: 1.0, formats: { hardcover: 3, trade: 3, large: 2 } },
  Other: { n: 60, era: [2000, 25], pages: [250, 0.4], series: 0.0, prolific: 1.0, formats: { trade: 4, hardcover: 2 } },
};

// Spine colours for each genre. The colours are muted, except for children's books.
const PALETTES = {
  'Literary fiction': ['#efe8d8', '#1f2a44', '#7a2e2e', '#d9cbb0', '#2f4f4f', '#c4a46a', '#151515', '#e8e2d0', '#6b7f6a', '#a33b2b', '#f3efe6', '#5a4a6a', '#3e5c76', '#b9a07a'],
  'Historical fiction': ['#5a2e1f', '#2d3b2f', '#7c5a2b', '#1e2b3a', '#8b2f2f', '#d8c7a3', '#3f3a32', '#6d5a3c'],
  'Mystery & thriller': ['#121212', '#1b1b1b', '#8f1d1d', '#c9a227', '#20304a', '#f0ece2', '#3d3d3d', '#b33a1f', '#2a3f3f'],
  Romance: ['#f2c6c2', '#e8a0a8', '#f6e3d1', '#b84a6b', '#7fa7c9', '#f4d7a1', '#c9e0d0', '#9b6fa3', '#fbeee6'],
  'Myth & legend': ['#1d2b4a', '#b8892f', '#2b2b2b', '#7a3b1f', '#e6dccb', '#3d5a5a', '#8c6d3f'],
  'Science fiction': ['#0f1a2e', '#13324d', '#e8eef2', '#d14b1f', '#2b2b33', '#5a7d9a', '#f2b632', '#1f5f5f', '#0b0b0b'],
  Fantasy: ['#2a1f3d', '#163d2d', '#6b1f1f', '#c79a3b', '#1c2a40', '#3b2a1a', '#5f6b3a', '#e3d5b8', '#24343a'],
  Horror: ['#0d0d0d', '#5c0f0f', '#1a1a1a', '#e8e3d8', '#3a3a2e', '#8a1c1c'],
  'Young adult': ['#ef6f53', '#2b9eb3', '#f5c445', '#6b4fa3', '#e94f7f', '#1d3557', '#f4f1de', '#3aa17e', '#111827'],
  "Children's": ['#f29e4c', '#58a4b0', '#f1c453', '#ef476f', '#06d6a0', '#118ab2', '#ffd166', '#9b5de5', '#fefae0'],
  Poetry: ['#f2eee3', '#d9cfc1', '#2a2a2a', '#8c3b3b', '#486b5c', '#c7b48a', '#e9e1f0'],
  Drama: ['#ece5d5', '#2e2e2e', '#7b1e1e', '#c2a878', '#3a4a5e'],
  'Comics & graphic novels': ['#e63946', '#1d3557', '#f1faee', '#ffb703', '#2a9d8f', '#111111', '#fb8500', '#6d597a'],
  Manga: ['#f7f5f0', '#ffffff', '#f2efe8', '#faf7f2', '#141414'],
  'Biography & memoir': ['#f0ebe0', '#1e2d3d', '#b23a2f', '#d9c7a7', '#2c2c2c', '#5c7a8a', '#efe3c8'],
  History: ['#6e2a1e', '#1f2f45', '#2f3b2a', '#c7a96b', '#e7dfcd', '#3b2f28', '#8a1f1f'],
  'Science & technology': ['#f4f4f0', '#0b3c5d', '#d9a400', '#1b998b', '#ed6a5a', '#222222', '#2b4162'],
  'Mind & health': ['#ffd23f', '#f4f1ea', '#3bceac', '#ee4266', '#540d6e', '#0ead69', '#fffaf0'],
  'Philosophy & religion': ['#e9e4d8', '#22223b', '#4a4e69', '#9a8c98', '#7f5539', '#2f3e46', '#f2ecdf'],
  'Society & politics': ['#ffffff', '#d62828', '#003049', '#f77f00', '#111111', '#eae2b7'],
  'Business & money': ['#ffffff', '#0a2342', '#f5b700', '#2ca58d', '#ec4e20', '#1c1c1c'],
  'Arts & culture': ['#f2e8cf', '#386641', '#bc4749', '#222222', '#6a994e', '#a7c957', '#e9d8a6'],
  'Travel & places': ['#00798c', '#d1495b', '#edae49', '#30638e', '#f4f1de', '#003d5b'],
  'Home, food & hobbies': ['#f4a259', '#5b8e7d', '#bc4b51', '#f4e285', '#8cb369', '#ffffff'],
  'Reference & learning': ['#7b1e1e', '#1f3a5f', '#2e4a2e', '#e9e2cf', '#111111'],
  Other: ['#9a9a9a', '#c8b8a0', '#506070', '#e0d8c8'],
};
const MANGA_ACCENT = ['#e63946', '#1f6feb', '#ffb000', '#2a9d8f', '#8338ec', '#ff006e', '#0b7a75', '#f3722c'];

// Spine faces, by index into FONTS of spines.js, for each kind of genre.
const FONT_BY_GENRE = {
  serif: [0, 1, 2, 5, 0, 2],
  thriller: [3, 3, 4, 7, 5],
  sf: [4, 6, 3, 7, 4],
  fantasy: [1, 5, 2, 7],
  light: [5, 1, 6, 4],
  kids: [6, 4, 7],
  sans: [4, 6, 0, 2, 3],
};
const FONT_KIND = {
  'Literary fiction': 'serif', 'Historical fiction': 'fantasy', 'Mystery & thriller': 'thriller', Romance: 'light',
  'Myth & legend': 'fantasy', 'Science fiction': 'sf', Fantasy: 'fantasy', Horror: 'thriller',
  'Young adult': 'sf', "Children's": 'kids', Poetry: 'serif', Drama: 'serif', 'Comics & graphic novels': 'kids',
  Manga: 'sans', 'Biography & memoir': 'serif', History: 'serif', 'Science & technology': 'sans',
  'Mind & health': 'sans', 'Philosophy & religion': 'serif', 'Society & politics': 'sans', 'Business & money': 'sans',
  'Arts & culture': 'light', 'Travel & places': 'sans', 'Home, food & hobbies': 'kids', 'Reference & learning': 'serif',
  Other: 'sans',
};

function luminance(hex) {
  const n = parseInt(hex.slice(1), 16);
  const c = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => {
    const s = v / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
}

// Chooses the text colour, the accent, the material, and the style of a spine.
export function styleSpine(b, rng, palette) {
  const color = b.color ?? rng.pick(palette);
  const dark = luminance(color) < 0.2;
  let material = b.material;
  if (!material) {
    const old = (b.year ?? 2000) < 1960;
    if (b.hard) material = old ? rng.weighted({ leather: 2, cloth: 6 }) : rng.weighted({ paper: 7, cloth: 3 });
    else material = 'paper';
  }
  const foil = (material === 'cloth' || material === 'leather') && dark && rng.chance(0.75);
  const text = foil ? '#d6b46a' : dark ? rng.pick(['#f4efe4', '#ffffff', '#efe2c4']) : rng.pick(['#1a1a1a', '#202833', '#2b1d14']);
  let accent = b.accent;
  if (!accent) {
    if (foil) accent = '#c9a45c';
    else {
      const others = palette.filter((c) => c !== color && Math.abs(luminance(c) - luminance(color)) > 0.15);
      accent = others.length ? rng.pick(others) : text;
    }
  }
  const band = material === 'leather' ? 4 : rng.weighted({ 0: 4, 1: 3, 2: 2, 3: 2 });
  return { color, text, accent, material, foil, band: Number(band) };
}

function titleFor(genre, rng, given) {
  const n = () => rng.pick(NOUN);
  const a = () => rng.pick(ADJ);
  switch (genre) {
    case 'Mystery & thriller':
      return rng.pick([
        () => `The ${rng.pick(PLACE).replace(/^the /, '')} ${rng.pick(CRIME)}`,
        () => `Death at ${rng.pick(PLACE)}`,
        () => `The ${a()} ${rng.pick(['Witness', 'Hour', 'Door', 'Room', 'Key', 'Passenger', 'Guest'])}`,
        () => `${rng.pick(['Cold', 'Dead', 'Still', 'Black', 'Deep'])} ${rng.pick(['Water', 'Ground', 'Harbour', 'Snow', 'Silence'])}`,
        () => `A ${rng.pick(['Body', 'Murder', 'Secret', 'Shot'])} in ${rng.pick(PLACE)}`,
        () => `The ${rng.pick(['Ninth', 'Third', 'Seventh', 'Last'])} ${rng.pick(['Victim', 'Letter', 'Floor', 'Call'])}`,
      ])();
    case 'Romance':
      return rng.pick([
        () => `${a()} Hearts`,
        () => `The ${rng.pick(['Baker', 'Florist', 'Bookseller', 'Gardener', 'Neighbour'])}’s ${rng.pick(['Promise', 'Secret', 'Summer', 'Letter'])}`,
        () => `${rng.pick(['One', 'Every', 'Another'])} ${rng.pick(['Summer', 'Winter', 'Christmas', 'Weekend'])} in ${rng.pick(PLACE)}`,
        () => `Love, ${given}`,
        () => `The ${rng.pick(['Wedding', 'Holiday', 'Cottage', 'Bakery'])} on ${rng.pick(PLACE)}`,
      ])();
    case 'Myth & legend':
      return rng.pick([
        () => `${rng.pick(MYTH)} of ${rng.pick(MYTH_PLACE)}`,
        () => `The ${rng.pick(['Song', 'Daughter', 'Fall', 'Return', 'Labours', 'Voyage'])} of ${rng.pick(['Ariadne', 'Orpheus', 'Medea', 'Odin', 'Gilgamesh', 'Persephone', 'Isis', 'Cassandra', 'Freya', 'Brigid'])}`,
        () => `${rng.pick(['Norse', 'Greek', 'Celtic', 'Egyptian', 'Sumerian'])} ${rng.pick(['Myths', 'Legends', 'Tales'])}`,
      ])();
    case 'Science fiction':
      return rng.pick([
        () => `The ${rng.pick(SCI_ADJ)} ${rng.pick(SCI_NOUN)}`,
        () => `${rng.pick(SCI_NOUN)} ${rng.int(2, 99)}`,
        () => `${rng.pick(SCI_NOUN)}s of ${rng.pick(['Titan', 'Kepler', 'the Belt', 'Europa', 'Proxima', 'the Void', 'Ceres'])}`,
        () => `After the ${rng.pick(SCI_NOUN)}`,
      ])();
    case 'Fantasy':
      return rng.pick([
        () => `The ${rng.pick(FANT_NOUN)} of ${rng.pick(FANT_PLACE)}`,
        () => `${rng.pick(['A', 'The'])} ${rng.pick(['Crown', 'Song', 'Court', 'Feast'])} of ${rng.pick(['Ash', 'Thorns', 'Ravens', 'Embers', 'Iron', 'Stars', 'Bones'])}`,
        () => `The ${a()} ${rng.pick(FANT_NOUN)}`,
        () => `${rng.pick(FANT_NOUN)}${rng.pick(['bound', 'fall', 'sworn', 'born'])}`,
      ])();
    case 'Horror':
      return rng.pick([
        () => `The ${rng.pick(['Hollow', 'Drowned', 'Hungry', 'Quiet', 'Pale'])} ${rng.pick(['House', 'Children', 'Hour', 'Woods', 'Ones'])}`,
        () => `${rng.pick(['Below', 'Beneath', 'Behind'])} the ${rng.pick(['Floorboards', 'Ice', 'Water', 'Stairs'])}`,
        () => `${rng.pick(['Teeth', 'Rot', 'Hush', 'Bloom', 'Lure'])}`,
      ])();
    case 'Young adult':
      return rng.pick([
        () => `The ${a()} ${rng.pick(['Girl', 'Boy', 'Rebellion', 'Trials', 'Games', 'Academy', 'Heir'])}`,
        () => `${rng.pick(['Shatter', 'Spark', 'Ember', 'Hollow', 'Wild'])}${rng.pick(['', ' Me', ' Heart', ' Light'])}`,
        () => `We Were ${rng.pick(['Stars', 'Strangers', 'Wolves', 'Liars', 'Giants'])}`,
      ])();
    case "Children's":
      return rng.pick([
        () => `The ${rng.pick(['Little', 'Brave', 'Sleepy', 'Very Busy', 'Curious'])} ${rng.pick(['Fox', 'Bear', 'Owl', 'Mouse', 'Hedgehog', 'Whale', 'Dragon'])}`,
        () => `${given} and the ${rng.pick(['Moon', 'Giant', 'Secret Door', 'Paper Boat', 'Lost Kite'])}`,
        () => `Where the ${rng.pick(['Snow', 'Wind', 'Sea', 'Owls'])} ${rng.pick(['Sleeps', 'Goes', 'Sings'])}`,
      ])();
    case 'Poetry':
      return rng.pick([
        () => `${rng.pick(['Selected', 'Collected', 'New and Selected'])} Poems`,
        () => `${a()} ${rng.pick(['Weather', 'Psalms', 'Hours', 'Songs', 'Elegies', 'Notebooks'])}`,
        () => `${n()} ${rng.pick(['Poems', 'Sonnets', 'Lines'])}`,
      ])();
    case 'Drama':
      return rng.pick([
        () => `${rng.pick(['Three', 'Four', 'Collected', 'Early'])} Plays`,
        () => `The ${rng.pick(['Visit', 'Inheritance', 'Guests', 'Lighthouse', 'Waiting Room'])}`,
        () => `${given}: A Play in ${rng.pick(['Two', 'Three', 'Five'])} Acts`,
      ])();
    case 'Comics & graphic novels':
      return rng.pick([
        () => `${rng.pick(['Ink', 'Panel', 'Line', 'Gutter'])} ${rng.pick(['City', 'Stories', 'Kids', 'Year'])}`,
        () => `The ${a()} ${rng.pick(['Detective', 'Hero', 'Machine', 'Town'])}`,
        () => `${given}’s ${rng.pick(['Summer', 'Notebook', 'Odyssey'])}`,
      ])();
    default: {
      const t = TOPICS[genre];
      if (t) {
        const head = rng.pick(t.head);
        return rng.chance(0.6) ? `${head}: ${rng.pick(t.sub)}` : head;
      }
      // Literary and historical fiction, and Other.
      return rng.pick([
        () => `The ${n()}`,
        () => `The ${a()} ${n()}`,
        () => `${n()} of ${rng.pick(NOUN)}`,
        () => `The ${n()} at ${rng.pick(PLACE)}`,
        () => `${a()} ${n()}`,
        () => `A ${rng.pick(['Year', 'Summer', 'Winter', 'Season'])} in ${rng.pick(PLACE)}`,
        () => `What the ${n()} ${rng.pick(['Knew', 'Kept', 'Forgot', 'Remembered'])}`,
        () => `${given}`,
        () => `The ${n()}’s ${rng.pick(['Daughter', 'Wife', 'Apprentice', 'Return', 'Garden'])}`,
        () => `Under the ${a()} ${rng.pick(['Sky', 'Moon', 'Roof', 'Bridge'])}`,
      ])();
    }
  }
}

function seriesNameFor(genre, rng, surname) {
  switch (genre) {
    case 'Mystery & thriller':
      return rng.pick([`Inspector ${rng.pick(SURNAMES)}`, `The ${rng.pick(PLACE).replace(/^the /, '')} Mysteries`, `${rng.pick(GIVEN)} ${rng.pick(SURNAMES)} Investigates`]);
    case 'Fantasy':
      return rng.pick([`The ${rng.pick(FANT_NOUN)} Cycle`, `Chronicles of ${rng.pick(FANT_PLACE)}`, `The ${rng.pick(FANT_NOUN)} Saga`]);
    case 'Science fiction':
      return rng.pick([`The ${rng.pick(SCI_NOUN)} Sequence`, `${rng.pick(SCI_NOUN)} Trilogy`, `The ${rng.pick(SCI_ADJ)} Expanse`]);
    case 'Manga':
      return rng.pick([
        `${rng.pick(['Blue', 'Moon', 'Spirit', 'Iron', 'Star', 'Night', 'Sky'])} ${rng.pick(['Blade', 'Academy', 'Runner', 'Diary', 'Garden', 'Express', 'Hunter'])}`,
        `${rng.pick(['Hikari', 'Sora', 'Yume', 'Kaze', 'Hoshi', 'Mizu'])} no ${rng.pick(['Michi', 'Uta', 'Kuni', 'Mori'])}`,
      ]);
    default:
      return rng.pick([`The ${surname} Saga`, `The ${rng.pick(NOUN)} Quartet`, `${rng.pick(PLACE)}`, `The ${rng.pick(ADJ)} Years`]);
  }
}

// How many books one author has: most authors have one or two, a few have dozens.
function authorBookCount(rng, prolific) {
  const r = rng.next();
  if (r < 0.46) return 1;
  if (r < 0.66) return 2;
  if (r < 0.77) return 3;
  if (r < 0.88) return rng.int(4, 6);
  if (r < 0.96) return Math.round(rng.int(7, 14) * prolific);
  return Math.min(48, Math.round(rng.int(15, 32) * prolific));
}

export function generateBooks(seed = 20261019, total = 10000) {
  const rng = makeRng(seed);
  const profileSum = Object.values(GENRE_PROFILE).reduce((s, p) => s + p.n, 0);
  const counts = GENRES.map((g) => Math.round((GENRE_PROFILE[g].n / profileSum) * total));
  counts[0] += total - counts.reduce((s, n) => s + n, 0);

  const books = [];
  const usedAuthors = new Set();
  const usedTitles = new Set();
  let serial = 0;

  GENRES.forEach((genre, gi) => {
    const p = GENRE_PROFILE[genre];
    let left = counts[gi];
    while (left > 0) {
      let given, surname;
      do {
        given = rng.pick(GIVEN);
        surname = rng.pick(SURNAMES);
      } while (usedAuthors.has(given + ' ' + surname));
      usedAuthors.add(given + ' ' + surname);
      const n = Math.min(left, authorBookCount(rng, p.prolific));
      left -= n;

      const start = Math.round(Math.min(2024, Math.max(1880, rng.normal(p.era[0], p.era[1]))));
      const careerEnd = Math.min(2026, start + rng.int(Math.min(4, n), Math.max(6, n * 2)));
      // Groups the books of this author into series blocks and single books.
      const groups = [];
      let rest = n;
      while (rest > 0) {
        if (rest >= 2 && rng.chance(p.series)) {
          const size = genre === 'Manga' ? rest : Math.min(rest, rng.int(2, rng.chance(0.3) ? 9 : 4));
          groups.push(size);
          rest -= size;
        } else {
          groups.push(1);
          rest -= 1;
        }
      }
      let year = start;
      const span = Math.max(1, careerEnd - start);
      const step = span / n;
      for (const size of groups) {
        const series = size > 1 ? seriesNameFor(genre, rng, surname) : null;
        for (let i = 0; i < size; i++) {
          let title;
          if (genre === 'Manga') title = `${series ?? seriesNameFor(genre, rng, surname)}, Vol. ${i + 1}`;
          else {
            let tries = 0;
            do {
              title = titleFor(genre, rng, rng.pick(GIVEN));
              tries++;
              if (tries > 6) title += ` (${rng.pick(['A Novel', 'Stories', 'Book ' + (i + 1)])})`;
            } while (usedTitles.has(title) && tries < 12);
          }
          usedTitles.add(title);
          serial++;
          const id = 'g' + String(serial).padStart(5, '0');
          const pages = Math.max(24, Math.round(Math.exp(rng.normal(Math.log(p.pages[0]), p.pages[1]))));
          const format = rng.weighted(p.formats);
          books.push({
            id, title, given, surname, author: `${given} ${surname}`, genre,
            series, seriesIndex: series ? i + 1 : null,
            year: Math.min(2026, Math.round(year)), pages, format,
            status: rng.chance(0.27) ? 'unread' : 'finished', progress: 0,
            font: rng.pick(FONT_BY_GENRE[FONT_KIND[genre]]),
            caps: rng.chance(genre === 'Mystery & thriller' || genre === 'Horror' ? 0.6 : 0.25),
          });
          year += series ? step * rng.range(0.4, 0.9) : step * rng.range(0.6, 1.4);
        }
      }
    }
  });

  // A few books are being read.
  for (let i = 0; i < 6; i++) {
    const b = books[rng.int(0, books.length - 1)];
    b.status = 'reading';
    b.progress = rng.range(0.05, 0.9);
  }
  return books;
}

export function paletteFor(genre) {
  return PALETTES[genre];
}

export function mangaAccent(rng) {
  return rng.pick(MANGA_ACCENT);
}
