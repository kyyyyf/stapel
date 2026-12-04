// A sample for the tsx language: the lists are in `sample.tsx.*expected`.

import React from "react-local";
import { Badge } from "./badge";

export interface Props {
  title: string;
}

export function Card(props: Props) {
  return (
    <section>
      <Badge label={props.title} />
    </section>
  );
}

export const lazy = () => import("./lazy-card");
