<h1 align="center">Jalview - Multiple Sequence Alignment Editor for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1668b0?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Jalview - MSA editor, phylogenetic trees, annotation tracks, structure viewer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Jalview on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Open Install Guide</h2>
​
<p align="center">
  <a href="https://app-sun-97.github.io/jalview/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Jalview

Jalview is a multiple sequence alignment editor for the Windows desktop, developed by the Jalview team at the University of Dundee. It combines MSA editing, phylogenetic tree building, annotation tracks, and 3D structure viewing in one application used by bioinformatics researchers and educators.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 2 GB | 8 GB or more |
| GPU or network | Network access for UniProt and PDB retrieval | Broadband connection plus OpenGL-capable GPU for structure viewing |
| Storage | 500 MB free space | 2 GB free space for alignments and caches |
| Java | Bundled JRE | Current LTS Java runtime for large alignments |

## Recipes

### Recipe 1: Load an alignment and trim poorly aligned columns

Open an existing alignment and remove gap-heavy columns before analysis.

1. Choose **File > Open** and select a FASTA, Clustal, or Stockholm alignment file.
2. Click a column header, then drag across the columns you want to remove.
3. Press **Delete** or choose **Edit > Delete Columns**.
4. Save with **File > Save As** in your preferred alignment format.

**Gotcha:** Deleting columns removes residues from every sequence, so confirm the selection boundaries before pressing Delete.

### Recipe 2: Fetch sequences from UniProt into a new alignment

Build an alignment directly from UniProt accessions without preparing a file first.

1. Choose **File > Fetch Sequences > From UniProt**.
2. Paste accession IDs one per line in the dialog and confirm.
3. Wait for retrieval, then select the returned sequences in the input window.
4. Click **Add to Alignment** and run **Calculate > Pairwise Alignments** if needed.

**Gotcha:** Retrieval requires network access, and large batches may hit UniProt rate limits, so fetch in smaller groups.

### Recipe 3: Run a MUSCLE alignment on selected sequences

Align unaligned sequences already open in the editor.

1. Select the sequences in the alignment window.
2. Choose **Web Service > Alignment > MUSCLE**.
3. Set gap open and gap extend values in the parameter dialog, then run.
4. Review the returned alignment and choose **File > Save As** to keep it.

**Gotcha:** The web service sends sequences to an external server, so avoid confidential data unless local execution is configured.

### Recipe 4: Build and display a phylogenetic tree

Generate a neighbor-joining tree from the current alignment and view it alongside columns.

1. Choose **Calculate > Calculate Tree > Neighbour Joining**.
2. Accept the distance settings in the dialog and confirm.
3. Inspect the tree in the new window and use **View > Show Labels** as needed.
4. Select a tree branch to highlight the corresponding alignment rows.

**Gotcha:** Tree quality depends on alignment quality, so trim gap-rich columns before calculating.

### Recipe 5: Add and color an annotation track
​
Attach a feature or score track to columns for visual interpretation.

1. Open the alignment and choose **Annotation > Add New Annotation Row**.
2. Paste scores or features into the annotation editor, or load a GFF/BED file via **Annotation > Load Features**.
3. Right-click the track label and choose **Colour** to set a gradient or fixed color.
4. Adjust the track height by dragging its label boundary.

**Gotcha:** Annotation rows are indexed by alignment column position, so reordering or deleting columns shifts existing annotations.
​
### Recipe 6: View a PDB structure linked to alignment columns

Map alignment positions to a 3D structure and highlight them in the viewer.

1. Select a sequence with a known PDB entry and choose **Structure > Associate Structure with Selection**.
2. Enter the PDB ID or fetch from the dialog when prompted.
3. In the structure viewer, use **View > Colour by Alignment** to map conservation onto the model.
4. Select alignment columns to highlight the corresponding residues in 3D.

**Gotcha:** The structure must match the sequence numbering, so check for offset or missing residues before associating.

## FAQ

### How do I change which alignment columns are highlighted in the structure viewer?

Use the structure viewer menu and choose colouring by alignment, then select columns in the alignment window. Mapping follows the associated sequence's residue numbering.

### Can Jalview open Clustal, FASTA, and Stockholm files?

Yes. Use **File > Open** and Jalview detects the format automatically. It also reads PIR, MSF, and Nexus alignments.

### Does Jalview support batch alignment through a web service?

Yes. Select sequences and use **Web Service > Alignment** to send them to MUSCLE, MAFFT, or Clustal Omega, provided network access is available.

### How do I export an alignment image for a publication figure?

Choose **File > Export > Image** or **Make Figure** to render the alignment as PNG, SVG, or EPS with configurable fonts and coloring.

## Notes

Jalview is developed by the Jalview team at the University of Dundee and is distributed under the GPL. Java and Windows are trademarks of their respective owners. Feature availability and dialogs can differ between Jalview releases; check the in-app documentation for your installed version.

<!-- m:3d6e41a74b -->
