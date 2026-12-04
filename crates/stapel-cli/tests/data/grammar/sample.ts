// A sample for the TypeScript grammar library: the lists are in `sample.ts.*expected`.

import { Shape } from "./shape";
import type { Id } from "./ids";
export * from "./all";
const load = require("./load");

export interface Point {
  x: number;
  y: number;
}

export enum Color {
  Red,
  Blue,
}

export type Pair = [Point, Point];

export class Canvas {
  area(shape: Shape): number {
    return shape.size;
  }
}

export function origin(): Point {
  return { x: 0, y: 0 };
}

export const count = load("./not-a-literal-import").length;
