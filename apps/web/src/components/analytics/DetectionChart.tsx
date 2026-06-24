'use client';

interface DetectionChartProps {
  data: {
    timestamp: string;
    count: number;
  }[];
  isLoading: boolean;
}

export default function DetectionChart({ data, isLoading }: DetectionChartProps) {
  if (isLoading) {
    return (
      <div className="border rounded-lg p-4">
        <h3 className="text-lg font-semibold mb-3">PII Detection Trends</h3>
        <div className="h-64 bg-gray-100 rounded animate-pulse"></div>
      </div>
    );
  }

  const maxCount = Math.max(...data.map((d) => d.count), 1);

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">PII Detection Trends</h3>
      <div className="h-64 flex items-end gap-2">
        {data.map((point, index) => (
          <div
            key={index}
            className="flex-1 flex flex-col items-center"
            style={{ height: '100%' }}
          >
            <div
              className="w-full bg-blue-500 rounded-t transition-all hover:bg-blue-600"
              style={{
                height: `${(point.count / maxCount) * 100}%`,
                minHeight: '4px',
              }}
              title={`${point.count} detections`}
            />
            <div className="text-xs text-gray-500 mt-1 truncate w-full text-center">
              {new Date(point.timestamp).toLocaleTimeString([], {
                hour: '2-digit',
                minute: '2-digit',
              })}
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
