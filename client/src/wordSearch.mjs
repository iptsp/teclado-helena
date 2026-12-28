// Returns up to `limit` words that start with `prefix`.
// `words` must be sorted by the default JavaScript string comparison.
export const findWordsStartingWith = (words, prefix, limit) => {
    let low = 0;
    let high = words.length;

    while (low < high) {
        const middle = (low + high) >>> 1;
        if (words[middle] < prefix) {
            low = middle + 1;
        } else {
            high = middle;
        }
    }

    const matchingWords = [];
    while (matchingWords.length < limit && low < words.length && words[low].startsWith(prefix)) {
        matchingWords.push(words[low]);
        low += 1;
    }

    return matchingWords;
}
