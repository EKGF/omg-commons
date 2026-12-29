//! Compares the Commons edition that GraphArch makes with the OMG's formal
//! Commons 1.3 specification (formal/26-06-05): structure, typography and
//! terms, with corresponding pages side by side.
mod acceptance;
mod pdf_pages;

use {
    acceptance::{
        Acceptance, AcceptanceReport, Criterion, Edition, OmgReference, PageAnchor, PagePair, Side,
    },
    anyhow::{Context, Result, bail, ensure},
    std::path::PathBuf,
};

/// Criteria the edition does not meet yet, each with the work that meets it.
/// A criterion leaves this list in the change that meets it.
const OPEN: &[(Criterion, &str)] = &[
    (
        Criterion::CoverTypography,
        "owner decision: rows at 11 pt keep the Edition row on one line",
    ),
    (
        Criterion::PageSize,
        "owner decision: US Letter, as the OMG LaTeX template",
    ),
    (
        Criterion::OntologyChapters,
        "owner decision: chapter order, \"Ontology:\" titles, About chapter",
    ),
    (
        Criterion::FigureCaptions,
        "follows the ontology chapter order",
    ),
    (
        Criterion::TableCaptions,
        "owner decision: \"Commons\" in ontology titles; OMG's 6-1/7-1 hyphen \
         vs 8.1 dot; About chapter metadata table",
    ),
    (
        Criterion::FrontMatterPages,
        "owner decision: front matter length",
    ),
    (
        Criterion::PageCount,
        "136 vs 166 pages: OMG table rows carry more vertical space",
    ),
    (
        Criterion::Terms,
        "harness: Name cells wrap long local names at different points",
    ),
];

fn main() -> Result<()> {
    let arguments = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>();
    let [ours, omg, root] = arguments.as_slice() else {
        bail!(
            "usage: commons-comparison <edition.pdf> <formal-26-06-05.pdf> \
             <report directory>"
        );
    };
    let ours = Edition::read(
        Side::GraphArch,
        std::fs::read(ours).with_context(|| format!("cannot read {}", ours.display()))?,
    )?;
    let omg = Edition::read(Side::Omg, OmgReference::read(omg)?)?;
    let findings = Acceptance {
        omg: &omg,
        ours: &ours,
    }
    .findings()?;
    let pages = root.join("pages");
    std::fs::create_dir_all(&pages)?;
    let pairs = PageAnchor::ALL
        .iter()
        .enumerate()
        .map(|(index, anchor)| PagePair::render(*anchor, &omg, &ours, &pages, index))
        .collect::<Result<Vec<_>>>()?;
    let report = AcceptanceReport {
        findings: &findings,
        pairs: &pairs,
        open: OPEN,
    };
    report.write(&root.join("report.md"))?;
    println!("{}", report.markdown());
    let unexpected = findings
        .iter()
        .filter(|finding| {
            finding.met
                == OPEN
                    .iter()
                    .any(|(criterion, _)| *criterion == finding.criterion)
        })
        .map(|finding| {
            if finding.met {
                format!("{} is met; remove it from OPEN", finding.criterion)
            } else {
                format!("{} is not met: {finding:?}", finding.criterion)
            }
        })
        .collect::<Vec<_>>();
    ensure!(unexpected.is_empty(), "{}", unexpected.join("\n"));
    Ok(())
}
