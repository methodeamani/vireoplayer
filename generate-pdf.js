const fs = require('fs');
const path = require('path');
const puppeteer = require('puppeteer');
const markdownIt = require('markdown-it');

const md = markdownIt({
  html: true,
  linkify: true,
  typographer: true
});

// Read markdown
const markdown = fs.readFileSync('ARCHITECTURE.md', 'utf-8');

// Convert to HTML (mermaid blocks stay as code blocks)
let htmlContent = md.render(markdown);

// Wrap mermaid code blocks in div.mermaid for rendering
htmlContent = htmlContent.replace(
  /<pre><code class="language-mermaid">([\s\S]*?)<\/code><\/pre>/g,
  '<div class="mermaid">$1</div>'
);

const fullHtml = `
<!DOCTYPE html>
<html lang="fr">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>VireoPlayer — Architecture & Flux d'informations</title>
  <script src="https://cdn.jsdelivr.net/npm/mermaid@10/dist/mermaid.min.js"></script>
  <style>
    * { box-sizing: border-box; }
    body {
      font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, sans-serif;
      line-height: 1.6;
      color: #1a1a2e;
      background: #ffffff;
      margin: 0;
      padding: 40px 60px;
      max-width: 900px;
      margin: 0 auto;
    }
    h1 { color: #0f172a; border-bottom: 2px solid #2dd4bf; padding-bottom: 8px; margin-top: 40px; }
    h2 { color: #1e293b; border-bottom: 1px solid #e2e8f0; padding-bottom: 6px; margin-top: 36px; }
    h3 { color: #334155; margin-top: 28px; }
    h4 { color: #475569; margin-top: 24px; }
    code { background: #f1f5f9; padding: 2px 6px; border-radius: 4px; font-size: 0.9em; }
    pre { background: #0f172a; color: #e2e8f0; padding: 16px; border-radius: 8px; overflow-x: auto; }
    pre code { background: none; padding: 0; font-size: 0.85em; }
    table { width: 100%; border-collapse: collapse; margin: 16px 0; }
    th, td { border: 1px solid #e2e8f0; padding: 10px 12px; text-align: left; }
    th { background: #f8fafc; font-weight: 600; }
    tr:nth-child(even) { background: #f8fafc; }
    .mermaid { text-align: center; margin: 24px 0; background: #f8fafc; border-radius: 8px; padding: 16px; }
    blockquote { border-left: 4px solid #2dd4bf; padding-left: 16px; color: #64748b; margin: 16px 0; }
    hr { border: none; border-top: 1px solid #e2e8f0; margin: 32px 0; }
    @page { margin: 2cm; }
    @media print {
      body { padding: 0; max-width: none; }
    }
  </style>
</head>
<body>
  ${htmlContent}
  <script>
    mermaid.initialize({
      startOnLoad: true,
      theme: 'default',
      flowchart: { useMaxWidth: true, htmlLabels: true },
      sequence: { useMaxWidth: true },
      themeVariables: {
        primaryColor: '#0f172a',
        primaryTextColor: '#0f172a',
        primaryBorderColor: '#2dd4bf',
        lineColor: '#475569',
        secondaryColor: '#f1f5f9',
        tertiaryColor: '#e2e8f0'
      }
    });
  </script>
</body>
</html>
`;

async function generatePdf() {
  const htmlPath = path.join(__dirname, 'architecture-temp.html');
  const pdfPath = path.join(__dirname, 'ARCHITECTURE.pdf');
  
  fs.writeFileSync(htmlPath, fullHtml);
  
  const browser = await puppeteer.launch({
    headless: 'new',
    args: ['--no-sandbox', '--disable-setuid-sandbox']
  });
  
  const page = await browser.newPage();
  await page.goto(`file://${htmlPath}`, { waitUntil: 'networkidle0' });
  
  // Wait for mermaid to render
  await page.evaluate(() => {
    return new Promise(resolve => {
      if (window.mermaid) {
        mermaid.run().then(resolve);
      } else {
        setTimeout(resolve, 3000);
      }
    });
  });
  
  await page.pdf({
    path: path.join(__dirname, 'ARCHITECTURE.pdf'),
    format: 'A4',
    printBackground: true,
    margin: { top: '2cm', right: '2cm', bottom: '2cm', left: '2cm' }
  });
  
  await browser.close();
  fs.unlinkSync(htmlPath);
  console.log('PDF généré:', path.join(__dirname, 'ARCHITECTURE.pdf'));
}

generatePdf().catch(console.error);
