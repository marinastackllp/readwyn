// The five genre families and their genres, in shelf order. "Other" comes last.

export const FAMILIES = [
  {
    name: 'Fiction',
    genres: ['Literary fiction', 'Historical fiction', 'Mystery & thriller', 'Romance', 'Myth & legend'],
  },
  {
    name: 'Speculative',
    genres: ['Science fiction', 'Fantasy', 'Horror'],
  },
  {
    name: 'Young readers',
    genres: ['Young adult', "Children's"],
  },
  {
    name: 'Poetry, drama & comics',
    genres: ['Poetry', 'Drama', 'Comics & graphic novels', 'Manga'],
  },
  {
    name: 'Nonfiction',
    genres: [
      'Biography & memoir', 'History', 'Science & technology', 'Mind & health',
      'Philosophy & religion', 'Society & politics', 'Business & money', 'Arts & culture',
      'Travel & places', 'Home, food & hobbies', 'Reference & learning',
    ],
  },
  {
    name: 'Other',
    genres: ['Other'],
  },
];

export const GENRES = FAMILIES.flatMap((f) => f.genres);

const familyOf = new Map();
const genreIndex = new Map();
FAMILIES.forEach((family, fi) => {
  for (const g of family.genres) {
    familyOf.set(g, fi);
    genreIndex.set(g, GENRES.indexOf(g));
  }
});

export function familyIndex(genre) {
  const fi = familyOf.get(genre);
  if (fi === undefined) throw new Error(`unknown genre: ${genre}`);
  return fi;
}

export function familyName(genre) {
  return FAMILIES[familyIndex(genre)].name;
}

export function genreOrder(genre) {
  const gi = genreIndex.get(genre);
  if (gi === undefined) throw new Error(`unknown genre: ${genre}`);
  return gi;
}
