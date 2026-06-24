'use client';

interface PIIEntity {
  type: string;
  text: string;
  start: number;
  end: number;
  confidence: number;
}

interface PreviewExportProps {
  original: string;
  transformed: string;
  detectedPII: PIIEntity[];
}

export default function PreviewExport({ original, transformed, detectedPII }: PreviewExportProps) {
  const exportAsJSON = () => {
    const data = {
      original,
      transformed,
      detectedPII,
      timestamp: new Date().toISOString(),
    };
    downloadFile(JSON.stringify(data, null, 2), 'preview-export.json', 'application/json');
  };

  const exportAsText = () => {
    const text = `Original:\n${original}\n\nTransformed:\n${transformed}\n\nDetected PII:\n${JSON.stringify(detectedPII, null, 2)}`;
    downloadFile(text, 'preview-export.txt', 'text/plain');
  };

  const exportAsCSV = () => {
    const headers = ['Type', 'Text', 'Start', 'End', 'Confidence'];
    const rows = detectedPII.map((entity) => [
      entity.type,
      `"${entity.text}"`,
      entity.start,
      entity.end,
      entity.confidence.toFixed(2),
    ]);
    const csv = [headers.join(','), ...rows.map((row) => row.join(','))].join('\n');
    downloadFile(csv, 'preview-export.csv', 'text/csv');
  };

  const downloadFile = (content: string, filename: string, mimeType: string) => {
    const blob = new Blob([content], { type: mimeType });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = filename;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
  };

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">Export Results</h3>
      <div className="space-y-2">
        <button
          onClick={exportAsJSON}
          className="w-full px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600 transition-colors"
        >
          Export as JSON
        </button>
        <button
          onClick={exportAsText}
          className="w-full px-4 py-2 bg-gray-500 text-white rounded hover:bg-gray-600 transition-colors"
        >
          Export as Text
        </button>
        <button
          onClick={exportAsCSV}
          className="w-full px-4 py-2 bg-green-500 text-white rounded hover:bg-green-600 transition-colors"
        >
          Export as CSV
        </button>
      </div>
    </div>
  );
}
