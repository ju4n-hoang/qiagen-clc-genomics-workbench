<h1 align="center">Qiagen Clc Genomics Workbench - NGS Assembly and Variant Analysis for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-4c9a2a?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><i>Qiagen Clc Genomics Workbench - NGS data analysis, read mapping, de novo assembly, variant calling</i></p>

<p align="center"><img src="./assets/cover.png" alt="Qiagen Clc Genomics Workbench on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Windows Setup Button</h2>

<p align="center">
  <a href="https://ju4n-hoang.github.io/qiagen-clc-genomics-workbench/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Qiagen Clc Genomics Workbench
​
Qiagen CLC Genomics Workbench is a desktop bioinformatics application from Qiagen for assembling, mapping, and analyzing next-generation sequencing data. It combines read trimming, reference mapping, de novo assembly, and variant detection in a single graphical environment aimed at molecular biology researchers.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Quad-core 2.0 GHz | 8-core 3.0 GHz or higher |
| RAM | 8 GB | 32 GB or more |
| GPU | Not required | Dedicated GPU for large assemblies |
| Storage | 20 GB free space | SSD with 100 GB or more free |
| Product-specific | Active Qiagen license and Java runtime bundled with installer | Workbench plus licensed plugins (e.g. Biomedical Genomics) |

## Recipes

### Recipe 1: Import and trim Illumina paired-end reads

Prepare raw FASTQ reads for downstream mapping by removing adapters and low-quality bases.

1. Open **File > Import > Illumina** and select the paired-end FASTQ files.
2. Choose **Trim sequences** in the import wizard and pick the adapter trim option.
3. Set a quality limit (e.g. 0.05) and minimum read length, then click **Next**.
4. Review the trimming summary and finish the import to create trimmed read tracks.

**Gotcha:** Adapter sequences differ between library prep kits, so confirm the adapter set matches your kit before trimming.

### Recipe 2: Map reads to a reference genome

Align trimmed reads against a reference sequence to produce a read mapping for variant analysis.

1. Select the trimmed reads and go to **Toolbox > NGS Core Tools > Map Reads to Reference**.
2. Load the reference genome from the **Reference sequence** field.
3. Choose a mapping option (e.g. **Map reads to reference**) and set mismatch and gap costs.
4. Run the tool and save the resulting mapping track.

**Gotcha:** Confirm the reference build matches the coordinate system of your annotation file, or variants will land on the wrong genomic positions.

### Recipe 3: Run a de novo assembly on microbial data

Assemble reads without a reference to reconstruct contigs for a bacterial genome.

1. Select the reads and open **Toolbox > De Novo Sequencing > De Novo Assembly**.
2. Pick an assembly algorithm (e.g. **De Novo Assembly** for short reads).
3. Set word size and bubble size, then add the reads to the assembly dialog.
4. Click **Run** and inspect the resulting contig list and N50 metrics.
​
**Gotcha:** Oversized word sizes on low-coverage data often fragment contigs, so start with the default and adjust upward only after reviewing the report.

### Recipe 4: Detect and filter variants against a reference

Identify single nucleotide variants and indels from a read mapping for downstream interpretation.

1. Open **Toolbox > NGS Core Tools > Variant Detection** with the mapping selected.
2. Set the reference and mapping inputs and choose a variant calling model.
3. Configure a minimum coverage and variant probability threshold.
4. Run the tool and apply the **Filter variants** tool to remove low-quality calls.

**Gotcha:** Low-coverage regions produce many false positives, so filter on coverage before exporting the variant table.

### Recipe 5: Create a read mapping report and coverage statistics

Generate coverage and duplication statistics to evaluate sequencing quality.

1. Select the mapping track and open **Toolbox > NGS Core Tools > Create Mapping Report**.
2. Check the coverage, duplication, and mismatch statistics options.
3. Run the tool and open the resulting report table.
4. Export the table via **File > Export > Table**.

**Gotcha:** Duplicate rates above roughly 20 percent usually indicate over-clustering and warrant a re-run before trusting the coverage numbers.

### Recipe 6: Export results as VCF and BAM for interoperability

Move calls and alignments into other tools such as IGV or a LIMS pipeline.

1. Select the variant table and use **File > Export > VCF**.
2. Choose the reference sequence so ALT alleles are resolved correctly.
3. Select the mapping track and use **File > Export > BAM** for alignments.
4. Confirm the exported files open in your downstream viewer.

**Gotcha:** Exporting a VCF without the matching reference can shift or misname variants, so always include the reference sequence at export time.

## FAQ

### How do I install a licensed plugin such as Biomedical Genomics?

Open **Plugins** from the Workbench menu and log in with your Qiagen account to download and activate licensed plugins. Plugin availability depends on your license tier and must be renewed alongside the main license.

### Where does Qiagen CLC Genomics Workbench store its local data?

Workbench saves projects and cache files under your user profile by default. Change the data location through the **Preferences** dialog if the default drive is too small for large read sets.

### Can I run the Workbench in batch mode for many samples?

Yes, use the built-in batch mode and command line tools to script imports, mappings, and variant detection across multiple samples. Batch execution still requires a valid license and does not bypass activation.

### Why does mapping take so long on my machine?

Mapping performance is driven by RAM and read count, and large genomes can exceed available memory. Review the memory settings in **Preferences** and close other applications before mapping whole-genome datasets.

## Notes

Qiagen, CLC Genomics Workbench, and related marks are trademarks of Qiagen N.V. This page is an independent guide for Windows users and is not affiliated with or endorsed by Qiagen. Refer to Qiagen's official documentation for license terms and product support.

<!-- m:f17cf2f016 -->
