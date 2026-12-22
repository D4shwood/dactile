// What Ctrl+F looks for (find.ts): apart from the bar, so it can be tested
// without a page.

import { SearchQuery } from "@codemirror/search";

export interface FindOptions {
  text: string;
  replace: string;
  caseSensitive: boolean;
  wholeWord: boolean;
  regexp: boolean;
}

const escapeRegex = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/// The query. Plain text ignoring case goes through a pattern of its own:
/// the editor folds case as English does, so "ı" wouldn't find "I".
export function queryOf(o: FindOptions): SearchQuery {
  if (o.regexp || o.caseSensitive) {
    return new SearchQuery({
      search: o.text,
      replace: o.replace,
      caseSensitive: o.caseSensitive,
      wholeWord: o.wholeWord,
      regexp: o.regexp,
      literal: !o.regexp,
    });
  }
  return new SearchQuery({
    search: escapeRegex(o.text).replace(/[iıIİ]/g, "[iıIİ]"),
    replace: o.replace.replace(/\$/g, "$$$$"),
    wholeWord: o.wholeWord,
    regexp: true,
  });
}
