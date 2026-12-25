/** The page description, form "1": the one contract with what composes a page
 *  (F-35). A part not there is left out; there is no number and no null. */

export type Label = { text: string; language?: string };

export type Card = { address: string; label: Label; definition: Label };

export type Part = { name: string; label: Label; card?: Card };

/** `property`: of a form, the one it changes; of an entity's concept, the one
 *  by which the entities of a list refer to it. */
export type Link = { model?: string; view?: string; on?: string; property?: string };

export type Signal = { code: string; text: Label };

export type Choice = { address: string; label: Label };

export type Reference = {
  entity: string;
  concept: Label;
  title?: string;
  signal?: Signal;
  link?: Link;
};

/** Under the name of its type: exactly one of these. */
export type Value = {
  text?: string;
  number?: string;
  unit?: Choice;
  yes_no?: boolean;
  date?: string;
  instant?: string;
  choice?: Choice;
  reference?: Reference;
};

export type Cell = { values?: Value[]; empty?: true; signal?: Signal };

export type Group<T> = Part & { items: T[] };

export type Entry = { label: Label; link: Link };

/** `link`: to its form; or `own`, the page of identity's own it is made on. */
export type Action = Part & { link?: Link; own?: string };

/** `actions`: what changes this one alone. */
export type Field = Part & { cell: Cell; actions?: Action[] };

/** `concept`: the entity's own, which stands for it where it has no name. */
export type Row = Reference & { cells: Cell[] };

/** `search`: it can be searched; `text`, by what these were found; `more`:
 *  more are found than these. */
export type List = {
  columns: Part[];
  rows: Row[];
  more?: string;
  search?: { text?: string; more: boolean };
  actions: Action[];
};

/** `of`: the concept of those that refer. */
export type Related = Part & { of?: Label; list?: List; signal?: Signal };

export type Detail = {
  entity: string;
  head: Field[];
  sections: Group<Field>[];
  related: Related[];
  actions: Action[];
};

/** The entities one is chosen from; `more`: there are more than these;
 *  `search`: the list of their concept can be searched. */
export type Among = { of: Reference[]; more: boolean; search?: true };

export type Input = Part & {
  /** The entity of the action it is about, and its own name, in the call. */
  entity: string;
  given: string;
  /** The call names the property too: a setting (D-397). */
  names?: true;
  type: "text" | "number" | "yes_no" | "date" | "instant" | "choice" | "reference";
  units?: Choice[];
  choices?: Choice[];
  concept?: Card;
  among?: Among;
  required: boolean;
  many: boolean;
  first: Value[];
};

/** `shown`: the one acted on, as it is named to the reader; `among`: one is
 *  chosen. */
export type Acts = { name: string; on?: string; shown?: Reference; concept?: Card; among?: Among; first?: Value[] };

export type Form = {
  action: string;
  entities: Acts[];
  reason_required: boolean;
  /** The person confirms it on a page of the system's own (D-173). */
  confirm?: boolean;
  groups: Group<Input>[];
};

export type Frame = {
  page: Link;
  /** Who is logged in. */
  reader: Reference;
  title: Label;
  language: string;
  times: { valid: string; known: string; now: boolean };
  scope: Label;
  navigation: Group<Entry>[];
};

export type Page = { form: string; frame: Frame } & (
  | { pattern: "list"; regions: List }
  | { pattern: "detail"; regions: Detail }
  | { pattern: "form"; regions: Form }
);
