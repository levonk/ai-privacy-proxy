'use client';

interface PIIEntity {
  type: string;
  text: string;
  start: number;
  end: number;
  confidence: number;
}

interface EntityDetailsProps {
  detectedPII: PIIEntity[];
}

export default function EntityDetails({ detectedPII }: EntityDetailsProps) {
  if (!detectedPII || detectedPII.length === 0) {
    return (
      <div className="border rounded-lg p-4">
        <h3 className="text-lg font-semibold mb-3">PII Entities</h3>
        <p className="text-gray-500 text-sm">No PII detected</p>
      </div>
    );
  }

  const groupedByType = detectedPII.reduce((acc, entity) => {
    if (!acc[entity.type]) {
      acc[entity.type] = [];
    }
    acc[entity.type].push(entity);
    return acc;
  }, {} as Record<string, PIIEntity[]>);

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">PII Entities ({detectedPII.length})</h3>
      <div className="space-y-3 max-h-96 overflow-y-auto">
        {Object.entries(groupedByType).map(([type, entities]) => (
          <div key={type} className="border rounded p-3">
            <div className="flex justify-between items-center mb-2">
              <span className="font-medium text-sm">{type}</span>
              <span className="text-xs bg-gray-200 px-2 py-1 rounded">
                {entities.length}
              </span>
            </div>
            <div className="space-y-1">
              {entities.map((entity, index) => (
                <div
                  key={`${type}-${index}`}
                  className="text-xs flex justify-between items-center"
                >
                  <span className="font-mono bg-gray-100 px-1 rounded truncate max-w-32">
                    {entity.text}
                  </span>
                  <span className="text-gray-500">
                    {(entity.confidence * 100).toFixed(0)}%
                  </span>
                </div>
              ))}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
