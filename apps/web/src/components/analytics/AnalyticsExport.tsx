'use client';

import { useState } from 'react';

interface AnalyticsExportProps {
  stats: {
    totalDetections: number;
    totalTransformations: number;
    avgConfidence: number;
    avgLatency: number;
  };
  detectionData: any[];
  transformData: any[];
  performanceData: any[];
}

export default function AnalyticsExport({
  stats,
  detectionData,
  transformData,
  performanceData,
}: AnalyticsExportProps) {
  const [isOpen, setIsOpen] = useState(false);

  const exportAsJSON = () => {
    const data = {
      stats,
      detectionData,
      transformData,
      performanceData,
      exportedAt: new Date().toISOString(),
    };
    downloadFile(JSON.stringify(data, null, 2), 'analytics-export.json', 'application/json');
    setIsOpen(false);
  };

  const exportAsCSV = () => {
    const csvRows = [
      ['Metric', 'Value'],
      ['Total Detections', stats.totalDetections],
      ['Total Transformations', stats.totalTransformations],
      ['Average Confidence', stats.avgConfidence],
      ['Average Latency', stats.avgLatency],
    ];
    const csv = csvRows.map((row) => row.join(',')).join('\n');
    downloadFile(csv, 'analytics-export.csv', 'text/csv');
    setIsOpen(false);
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
    <div className="relative">
      <button
        onClick={() => setIsOpen(!isOpen)}
        className="px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-600 transition-colors"
      >
        Export Data
      </button>
      {isOpen && (
        <div className="absolute right-0 mt-2 w-48 bg-white border rounded-lg shadow-lg z-10">
          <div className="p-2 space-y-1">
            <button
              onClick={exportAsJSON}
              className="w-full text-left px-3 py-2 hover:bg-gray-100 rounded"
            >
              Export as JSON
            </button>
            <button
              onClick={exportAsCSV}
              className="w-full text-left px-3 py-2 hover:bg-gray-100 rounded"
            >
              Export as CSV
            </button>
          </div>
        </div>
      )}
    </div>
  );
}
