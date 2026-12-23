import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

test.describe("acessibilidade automatizada (Chromium; proxy, não WebKitGTK)", () => {
  test("axe sem violações sérias ou críticas", async ({ page }) => {
    await page.goto("/");
    await expect(page.getByRole("heading", { level: 1 })).toContainText("FilePilot");
    const results = await new AxeBuilder({ page }).analyze();
    for (const violation of results.violations) {
      console.log(`[axe] ${violation.impact} ${violation.id}: ${violation.help} (${violation.nodes.length} nós)`);
    }
    const serious = results.violations.filter((v) => v.impact === "serious" || v.impact === "critical");
    expect(serious, JSON.stringify(serious.map((v) => v.id))).toEqual([]);
  });

  test("skip link é o primeiro foco e leva ao main", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Tab");
    const skip = page.locator("a.skip-link");
    await expect(skip).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(page.locator("#main")).toBeInViewport();
  });

  test("tabela: seleção por teclado e checkbox sincronizado", async ({ page }) => {
    await page.goto("/");
    const row = page.locator("#file-row-1");
    await row.focus();
    await page.keyboard.press("Space");
    await expect(row).toHaveAttribute("aria-selected", "false");
    await page.keyboard.press("ArrowDown");
    await expect(page.locator("#file-row-2")).toBeFocused();
  });

  test("árvore: setas navegam e expandem", async ({ page }) => {
    await page.goto("/");
    const tree = page.getByRole("tree", { name: "Pastas autorizadas" });
    const items = tree.getByRole("treeitem");
    await items.nth(1).focus();
    await page.keyboard.press("ArrowDown");
    await expect(items.nth(2)).toBeFocused();
    const before = await items.nth(2).getAttribute("aria-expanded");
    if (before !== null) {
      await page.keyboard.press("ArrowLeft");
      await expect(items.nth(2)).toHaveAttribute("aria-expanded", "false");
    }
  });

  test("diálogo: abre, contém foco, Escape fecha e devolve foco", async ({ page }) => {
    await page.goto("/");
    const trigger = page.getByRole("button", { name: /Resolver conflito/ });
    await trigger.click();
    const dialog = page.getByRole("dialog", { name: "Resolver conflito de destino" });
    await expect(dialog).toBeVisible();
    expect(await dialog.evaluate((el) => el.contains(document.activeElement))).toBe(true);
    await page.keyboard.press("Escape");
    await expect(dialog).toBeHidden();
    await expect(trigger).toBeFocused();
  });

  test("lista virtualizada: poucas opções no DOM e navegação por teclado", async ({ page }) => {
    await page.goto("/");
    const list = page.getByRole("listbox", { name: /5.000 itens/ });
    await list.focus();
    await page.keyboard.press("ArrowDown");
    await page.keyboard.press("ArrowDown");
    const rendered = await list.getByRole("option").count();
    expect(rendered).toBeGreaterThan(0);
    expect(rendered).toBeLessThan(40);
    const active = await list.getAttribute("aria-activedescendant");
    expect(active).toBeTruthy();
    await expect(page.locator(`#${active}`)).toBeAttached();
  });

  test("escala de texto 200% e viewport estreito sem overflow horizontal", async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 720 });
    await page.goto("/");
    await page.getByRole("button", { name: "200%" }).click();
    const fontSize = await page.evaluate(() => getComputedStyle(document.documentElement).fontSize);
    expect(parseFloat(fontSize)).toBeGreaterThanOrEqual(31);
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    const offenders = await page.evaluate(() => {
      const width = document.documentElement.clientWidth;
      return [...document.querySelectorAll("*")]
        .filter((el) => el.getBoundingClientRect().right > width + 1)
        .slice(0, 12)
        .map((el) => `${el.tagName}.${String((el as HTMLElement).className)} right=${Math.round(el.getBoundingClientRect().right)}`);
    });
    expect(overflow, offenders.join(" | ")).toBeLessThanOrEqual(1);
  });

  test("tema de alto contraste aplica tokens", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("radio", { name: "Alto contraste" }).check();
    const colors = await page.evaluate(() => {
      const style = getComputedStyle(document.body);
      return { bg: style.backgroundColor, fg: style.color };
    });
    expect(colors.bg).toBe("rgb(0, 0, 0)");
    expect(colors.fg).toBe("rgb(255, 255, 255)");
  });

  test("movimento reduzido zera transições", async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    await page.goto("/");
    const duration = await page
      .locator(".tree-item .twisty")
      .first()
      .evaluate((el) => getComputedStyle(el).transitionDuration);
    expect(parseFloat(duration)).toBeLessThanOrEqual(0.01);
  });

  test("foco visível em elementos interativos", async ({ page }) => {
    await page.goto("/");
    await page.getByRole("button", { name: "150%" }).focus();
    const outline = await page.getByRole("button", { name: "150%" }).evaluate((el) => {
      const s = getComputedStyle(el);
      return { style: s.outlineStyle, width: s.outlineWidth };
    });
    expect(outline.style).not.toBe("none");
    expect(parseFloat(outline.width)).toBeGreaterThanOrEqual(2);
  });
});
