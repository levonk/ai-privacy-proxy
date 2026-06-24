'use client';

import PIIHighlighter from './PIIHighlighter';

interface PIIEntity {
  type: string;
  text: string;
  start: number;
  end: number;
  confidence: number;
}

interface SideBySideProps {
  original: string;
  transformed: string;
  detectedPII: PIIEntity[];
}

export default function SideBySide({ original, transformed, detectedPII }: SideBySideProps) {
  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">Side-by-Side Comparison</h3>
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div>
          <h4 className="text-sm font-medium text-gray-600 mb-2">Original (with PII highlighted)</h4>
          <div className="border rounded p-3 bg-gray-50 min-h-32">
            <PIIHighlighter text={original} detectedPII={detectedPII} />
          </div>
        </div>
        <div>
          <h4 className="text-sm font-medium text-gray-600 mb-2">Transformed</h4>
          <div className="border rounded p-3 bg-gray-50 min-h-32">
            <span className="whitespace-pre-wrap">{transformed || 'No transformation applied'}</span>
          </div>
        </div>
      </div>
    </div>
  );
}
