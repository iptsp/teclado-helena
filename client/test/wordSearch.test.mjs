import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { findWordsStartingWith } from '../src/wordSearch.mjs';

// Same decoding and splitting as the browser
const file = readFileSync(new URL('../src/dataset/wordsList', import.meta.url));
const words = new TextDecoder().decode(file).split('\n').filter(Boolean);

test('the words list is sorted', () => {
    const index = words.findIndex((word, i) => i > 0 && words[i - 1] > word);
    assert.equal(index, -1, `"${words[index]}" is out of order`);
});

test('finds the same words as a full scan', () => {
    const prefixes = ['a', 'voc', 'você', 'ê', 'ç', 'z', 'zzz', words[0], words.at(-1)];
    for (let i = 0; i < words.length; i += 25000) {
        prefixes.push(words[i], words[i].slice(0, 3));
    }

    for (const prefix of prefixes) {
        const expected = words.filter((word) => word.startsWith(prefix)).slice(0, 2);
        assert.deepEqual(findWordsStartingWith(words, prefix, 2), expected, prefix);
    }
});

test('returns nothing from an empty list', () => {
    assert.deepEqual(findWordsStartingWith([], 'a', 2), []);
});
