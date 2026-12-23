export type EntryStatus = "ok" | "conflict" | "invalid" | "duplicate";

export type Entry = {
  id: number;
  name: string;
  kind: "file" | "dir";
  size: number;
  modified: string;
  status: EntryStatus;
  rule: string;
  destination: string;
  reasons: string[];
};

const reasonsOk = ["nome casou com o padrão da regra", "extensão reconhecida", "destino ainda não existe"];
const reasonsConflict = ["destino já existe com conteúdo diferente", "regra de mesma prioridade aponta para outro destino"];

export const entries: Entry[] = [
  { id: 1, name: "contrato_cliente_a.pdf", kind: "file", size: 482_113, modified: "2026-12-18", status: "ok", rule: "Contratos", destination: "Documentos/Jurídico/", reasons: reasonsOk },
  { id: 2, name: "nota_fiscal_2026-12.pdf", kind: "file", size: 91_002, modified: "2026-12-20", status: "ok", rule: "Notas fiscais", destination: "Documentos/Financeiro/2026/", reasons: reasonsOk },
  { id: 3, name: "logo-final.png", kind: "file", size: 2_204_991, modified: "2026-12-10", status: "conflict", rule: "Design", destination: "Projetos/Marca/Logos/", reasons: reasonsConflict },
  { id: 4, name: "IMG_0421.jpg", kind: "file", size: 4_881_220, modified: "2026-11-02", status: "ok", rule: "Fotos", destination: "Fotos/2026/", reasons: reasonsOk },
  { id: 5, name: "relatorio_v3.docx", kind: "file", size: 33_119, modified: "2026-12-21", status: "ok", rule: "Relatórios", destination: "Documentos/Relatórios/", reasons: reasonsOk },
  { id: 6, name: "projeto.psd", kind: "file", size: 88_120_004, modified: "2026-12-01", status: "ok", rule: "Design", destination: "Projetos/Marca/Fontes/", reasons: reasonsOk },
  { id: 7, name: "fonte-Inter.woff2", kind: "file", size: 188_221, modified: "2026-09-14", status: "duplicate", rule: "Fontes", destination: "Projetos/Marca/Fontes/", reasons: ["conteúdo idêntico a outra fonte já existente", "mesmo inode não: são cópias independentes"] },
  { id: 8, name: "planilha_orcamento.xlsx", kind: "file", size: 55_001, modified: "2026-12-19", status: "ok", rule: "Financeiro", destination: "Documentos/Financeiro/", reasons: reasonsOk },
  { id: 9, name: "baixa_fiscal.pdf", kind: "file", size: 102_441, modified: "2026-12-22", status: "ok", rule: "Notas fiscais", destination: "Documentos/Financeiro/2026/", reasons: reasonsOk },
  { id: 10, name: "arquivo (1).zip", kind: "file", size: 1_020_003, modified: "2026-12-11", status: "ok", rule: "Arquivos compactados", destination: "Arquivos/", reasons: reasonsOk },
  { id: 11, name: "video-demo.mp4", kind: "file", size: 144_220_331, modified: "2026-08-30", status: "ok", rule: "Vídeos", destination: "Mídia/Vídeos/", reasons: reasonsOk },
  { id: 12, name: "anotações.md", kind: "file", size: 4_001, modified: "2026-12-22", status: "ok", rule: "Texto", destination: "Documentos/Notas/", reasons: reasonsOk },
  { id: 13, name: "backup-old.tar.gz", kind: "file", size: 512_000_000, modified: "2025-12-01", status: "invalid", rule: "Backups", destination: "Backups/2025/", reasons: ["nome de destino excede 255 bytes após expansão do modelo", "requer revisão humana"] },
  { id: 14, name: "curriculo.pdf", kind: "file", size: 220_011, modified: "2026-07-04", status: "ok", rule: "Currículos", destination: "Documentos/Carreira/", reasons: reasonsOk },
  { id: 15, name: "manual.pdf", kind: "file", size: 8_200_111, modified: "2026-02-01", status: "ok", rule: "Manuais", destination: "Documentos/Manuais/", reasons: reasonsOk },
  { id: 16, name: "dados.csv", kind: "file", size: 91_220, modified: "2026-12-15", status: "ok", rule: "Dados", destination: "Projetos/Dados/", reasons: reasonsOk },
  { id: 17, name: "screenshot.png", kind: "file", size: 771_002, modified: "2026-12-22", status: "ok", rule: "Capturas", destination: "Imagens/Capturas/", reasons: reasonsOk },
  { id: 18, name: "invoice_2026.pdf", kind: "file", size: 44_119, modified: "2026-12-20", status: "conflict", rule: "Notas fiscais", destination: "Documentos/Financeiro/2026/", reasons: reasonsConflict },
  { id: 19, name: "foto família.jpg", kind: "file", size: 6_003_119, modified: "2026-10-12", status: "ok", rule: "Fotos", destination: "Fotos/2026/", reasons: reasonsOk },
  { id: 20, name: "instalador.deb", kind: "file", size: 78_112_044, modified: "2026-12-09", status: "ok", rule: "Instaladores", destination: "Downloads/Instaladores/", reasons: reasonsOk },
];

export type TreeNode = { name: string; children?: TreeNode[] };

export const tree: TreeNode = {
  name: "Raízes autorizadas",
  children: [
    { name: "Downloads", children: [{ name: "2026" }, { name: "Pendentes" }, { name: "Instaladores" }] },
    { name: "Documentos", children: [{ name: "Financeiro", children: [{ name: "2026" }] }, { name: "Jurídico" }, { name: "Relatórios" }] },
    { name: "Projetos", children: [{ name: "Marca", children: [{ name: "Logos" }, { name: "Fontes" }] }, { name: "Dados" }] },
    { name: "Fotos", children: [{ name: "2026" }] },
    { name: "Mídia", children: [{ name: "Vídeos" }] },
  ],
};

export const longList: string[] = Array.from({ length: 5000 }, (_, i) => {
  const n = String(i + 1).padStart(5, "0");
  return `arquivo-ficticio-${n}.dat · ${(i % 40) + 1} KB · regra ${(i % 7) + 1}`;
});

export function formatSize(bytes: number): string {
  if (bytes >= 1_000_000_000) return `${(bytes / 1_000_000_000).toFixed(1)} GB`;
  if (bytes >= 1_000_000) return `${(bytes / 1_000_000).toFixed(1)} MB`;
  if (bytes >= 1000) return `${(bytes / 1000).toFixed(1)} KB`;
  return `${bytes} B`;
}
