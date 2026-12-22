/** A page drawn by its pattern. */

import { DetailPage } from "./detail";
import { FormPage, type Told } from "./form";
import type { Page } from "./page";
import { written } from "./link";
import { ListPage } from "./list";

export function Pattern({ of, after, ...told }: { of: Page; after?: string | undefined } & Told) {
  switch (of.pattern) {
    case "list":
      return <ListPage of={of.regions} title={of.frame.title} page={of.frame.page} after={after} />;
    case "detail":
      return <DetailPage of={of.regions} />;
    case "form":
      return (
        <FormPage
          of={of.regions}
          title={of.frame.title}
          now={of.frame.times.valid}
          here={written({ link: of.frame.page })}
          {...told}
        />
      );
    default:
      return <p>This version of the shell cannot show this page.</p>;
  }
}
