/** A page drawn by its pattern. */

import { DetailPage } from "./detail";
import { place, type Done } from "./drafts";
import { FormPage } from "./form";
import type { Page } from "./page";
import { ListPage } from "./list";

export function Pattern({ of, after, done }: { of: Page; after?: string | undefined; done: Done }) {
  switch (of.pattern) {
    case "list":
      return <ListPage of={of.regions} title={of.frame.title} page={of.frame.page} after={after} />;
    case "detail":
      return <DetailPage of={of.regions} page={of.frame.page} />;
    case "form":
      return (
        <FormPage
          of={of.regions}
          title={of.frame.title}
          now={of.frame.times.valid}
          here={place(of.frame.page)}
          done={done}
        />
      );
    default:
      return <p>This version of the shell cannot show this page.</p>;
  }
}
