# Ícones

- `icon.svg` é a obra original do projeto (Apache-2.0), desenhada para o FilePilot.
- `icon.png` (512×512) é gerado do SVG **e versionado** porque o Tauri o lê em
  tempo de compilação:

  ```bash
  rsvg-convert -w 512 -h 512 icon.svg -o icon.png
  ```

- O ícone anterior, de origem não comprovável, foi preservado em armazenamento
  privado (com SHA-256) e substituído por este. Nenhum redesign de interface foi
  feito; o arquivo não é referenciado pela UI.
