# ABC-1 — First

## Sections
- description: new, 32 lines
- spec: new, 1 line
- design: new, 1 line
- proof: new, 1 line
- plan: new, 1 line

## Spec delta
```diff
  docs/spec/ccc.md
+ ---
+ id: CCC
+ ---
+ 
+ # Third
+ 
+ ## Out of scope
+ 
+ Nothing else.
+ ## CCC-1 — Third thing
+ 
+ When asked, the tool does a third thing.
+ Mark: read
  docs/spec/aaa.md
+ ## AAA-2 — Second thing
+ 
+ When asked, the tool does a second thing.
+ Mark: read
  ## AAA-1 — Does a thing
  
- When asked, the tool does a thing.
+ When asked, the tool does a changed thing.
  Mark: read
  docs/spec/bbb.md
- ## BBB-1 — Old one
- 
- When asked, the tool does old.
- Mark: read
+ - BBB-1 — Old one — removed in ABC-1
```

## Frame
```diff
 Source: the chat.
 ### Frame
 Frame line one.
```

## Criteria
```diff
 The spec.
```

## Decisions
```diff
 - 2026-12-22: Decision (the person): keep it.
```

## Design
```diff
 The design.
```

## Proof
```diff
 The proof.
```

## Plan
```diff
 TODO
```
