// pdf.js as the viewer uses it: its legacy build, which brings along what an
// older browser lacks (a phone's Safari a few versions back), where the main
// build would stop at the first page. Its types are the main build's.
export * from "pdfjs-dist/legacy/build/pdf.mjs";
export { default as workerUrl } from "pdfjs-dist/legacy/build/pdf.worker.min.mjs?url";
