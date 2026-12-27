import type { WholeWords, Words, WordsChange } from "../../../../shared/words/types";

export interface FreeProps {
  w: WholeWords;
  words: Words;
  send: (change: WordsChange) => Promise<unknown>;
}
