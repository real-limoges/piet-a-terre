# External References

Sources someone else wrote that this project cites: papers, specs, vendor documentation, standards, and pinned copies of pages the work depends on.
Anyone reading the code may need the source behind it, so each row below says where to get it.

**The papers aren't committed**, since they aren't ours to redistribute.
`just papers` downloads all of them here and checks each against its sha256 in `papers.sha256`.
A new paper gets a row in the table, a line in `papers.sha256`, and a `curl` line in the `papers` recipe.

**A file here is never edited.**
It is someone else's text.
When the source publishes a new version, replace the file and update its row, recording where it came from and when it was retrieved, so a reader can tell which version the code was written against.

Large sources are expensive to open, so keep their read cost in the index accurate and their `read_when` specific.

| File | Source | sha256 | Retrieved |
|---|---|---|---|
| `roy-teh-2008-mondrian-process.pdf` | Roy and Teh, "The Mondrian Process", NIPS 21, pages 1377 to 1384 (2008); `https://proceedings.neurips.cc/paper_files/paper/2008/file/fe8c15fed5f808006ce95eddb7366e35-Paper.pdf` | `986d8aa64e87a617d43b89972c59ad2a8bdf2613dde6f79db9d9d4f3441c2862` | 2026-12-18 |
| `lakshminarayanan-roy-teh-2014-mondrian-forests.pdf` | Lakshminarayanan, Roy, and Teh, "Mondrian Forests: Efficient Online Random Forests", NIPS 27 (2014); arXiv 1406.2673v2, `https://arxiv.org/abs/1406.2673v2` | `c88fd43feb55628715a10a229bd237857720edf2161646d18a637b4c9d5b2ef6` | 2026-12-18 |
| `balog-2016-mondrian-kernel.pdf` | Balog, Lakshminarayanan, Ghahramani, Roy, and Teh, "The Mondrian Kernel", UAI 2016; arXiv 1606.05241v1, `https://arxiv.org/abs/1606.05241v1` | `88158e3dff7c59242ebf73a1a77258a82bbc593f7aefde38b140e38919e39c3e` | 2026-12-18 |
