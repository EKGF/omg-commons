# The Commons Ontology Library in the style of the OMG

[GraphArch](https://github.com/EKGF/grapharch) makes this edition from the ontologies in this repository. It follows the
layout of the OMG's formal specification of Commons 1.3
([formal/26-06-05](https://www.omg.org/spec/Commons/1.3/PDF)): the cover, the notices, clauses 1 to 8, both annexes, the
tables and the 25 figures. EKGF made it with GraphArch: the OMG did not publish or approve
it, and the cover says so. The official specification is the one of the OMG.

The edition is not on [the website](https://ekgf.org/omg-commons/), which leaves out the logo of the OMG on purpose.

## Make it

With [GraphArch](https://ekgf.org/grapharch/) installed, in the root folder of this repository:

```sh
python3 edition/build.py
```

The PDF is in `output/edition/pdf/`, and the same text as a website in `output/edition/specification/`. The option
`--grapharch` names another GraphArch program, and `--output` another folder.

## Compare it with the official specification

The OMG's website does not answer programs, so save the
[PDF](https://www.omg.org/spec/Commons/1.3/PDF) with a browser first, or take the
[copy at the Internet Archive](https://web.archive.org/web/20261017231214id_/https://www.omg.org/spec/Commons/1.3/PDF).
The program checks by SHA-256 digest that it is the right file. It needs [Rust](https://rustup.rs/).

```sh
cargo run --manifest-path edition/comparison/Cargo.toml -- \
  output/edition/pdf/omg-spec-omg-commons.pdf <official.pdf> output/comparison
```

It compares the cover, the page size and margins, the clauses, the contents, the captions, the fonts and sizes, the
running footers, the number of pages, and the terms in clause 8. The result is in `output/comparison/report.md`, with
ten pages of both side by side in `output/comparison/pages/`.

What does not fit yet is in the list `OPEN` in [main.rs](comparison/src/main.rs), each with the reason. The program fails
when something else does not fit, and also when something in the list does fit, so that the list stays right.

[The workflow](../.github/workflows/edition.yml) does all this when the edition changes, and once a week with the latest
GraphArch.

## Where the parts come from

- **The ontologies**: the folders with a version date in this repository.
- **The logo**: <https://www.omg.org/images/logos/OMG-logo-web-sm.svg>, unchanged, retrieved on 2026-11-12, SHA-256
  `16869bd64078bd6068bb5fa3e029ed7faff201a91c3c9a79831708dca931dae0`.
- **The text**: the copyright holders, terms, preface, clauses 1 to 7 and annexes A and B are transcribed from
  formal/26-06-05. Line breaks inside web addresses are removed. GraphArch numbers the footnotes, so those of Annex B
  follow on from clause 1.
- **Figures 1 to 24**: the diagrams of formal/26-06-05, rendered at 200 dpi, cropped and reduced to 128 colours.
- **Figure 25**: the image in that PDF, on a white background, SHA-256
  `e00898abed13db003f2f14b5929542173ad7e9a4006f6ed202f0f6a5ae2200fb`.
- **The publication date**, 2026-03-24, is the date on which that PDF was made.
