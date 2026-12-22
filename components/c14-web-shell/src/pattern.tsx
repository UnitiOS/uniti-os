/** A page drawn by its pattern. */

import { DetailPage } from "./detail";
import { FormPage } from "./form";
import type { Link, Page } from "./page";
import { ListPage } from "./list";

export function Pattern({ of, after, done }: { of: Page; after?: string | undefined; done: (to?: Link) => void }) {
  switch (of.pattern) {
    case "list":
      return <ListPage of={of.regions} title={of.frame.title} page={of.frame.page} after={after} />;
    case "detail":
      return <DetailPage of={of.regions} />;
    case "form":
      return <FormPage of={of.regions} now={of.frame.times.valid} done={done} />;
    default:
      return <p>This version of the shell cannot show this page.</p>;
  }
}
