'use client';

interface PIIEntity {
  type: string;
  text: string;
  start: number;
  end: number;
  confidence: number;
}

interface PIIHighlighterProps {
  text: string;
  detectedPII: PIIEntity[];
}

export default function PIIHighlighter({ text, detectedPII }: PIIHighlighterProps) {
  if (!detectedPII || detectedPII.length === 0) {
    return <span className="whitespace-pre-wrap">{text}</span>;
  }

  const sortedPII = [...detectedPII].sort((a, b) => a.start - b.start);
  const highlightedParts: JSX.Element[] = [];
  let lastIndex = 0;

  sortedPII.forEach((entity) => {
    if (entity.start > lastIndex) {
      highlightedParts.push(
        <span key={`text-${lastIndex}`} className="whitespace-pre-wrap">
          {text.slice(lastIndex, entity.start)}
        </span>
      );
    }

    const colorClass = getPIIColorClass(entity.type);
    highlightedParts.push(
      <mark
        key={`pii-${entity.start}`}
        className={`px-1 rounded ${colorClass} cursor-pointer`}
        title={`${entity.type} (${(entity.confidence * 100).toFixed(1)}%)`}
      >
        {text.slice(entity.start, entity.end)}
      </mark>
    );

    lastIndex = entity.end;
  });

  if (lastIndex < text.length) {
    highlightedParts.push(
      <span key={`text-${lastIndex}`} className="whitespace-pre-wrap">
        {text.slice(lastIndex)}
      </span>
    );
  }

  return <div className="whitespace-pre-wrap">{highlightedParts}</div>;
}

function getPIIColorClass(type: string): string {
  const colorMap: Record<string, string> = {
    EMAIL: 'bg-yellow-200',
    PHONE: 'bg-blue-200',
    SSN: 'bg-red-200',
    CREDIT_CARD: 'bg-purple-200',
    DATE: 'bg-green-200',
    ADDRESS: 'bg-orange-200',
    NAME: 'bg-pink-200',
    URL: 'bg-cyan-200',
    IP_ADDRESS: 'bg-indigo-200',
  };

  return colorMap[type] || 'bg-gray-200';
}
