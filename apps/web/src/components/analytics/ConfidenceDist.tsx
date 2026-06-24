'use client';

interface ConfidenceDistProps {
  data: {
    range: string;
    count: number;
    percentage: number;
  }[];
  isLoading: boolean;
}

export default function ConfidenceDist({ data, isLoading }: ConfidenceDistProps) {
  if (isLoading) {
    return (
      <div className="border rounded-lg p-4">
        <h3 className="text-lg font-semibold mb-3">Confidence Distribution</h3>
        <div className="h-64 bg-gray-100 rounded animate-pulse"></div>
      </div>
    );
  }

  const totalCount = data.reduce((sum, item) => sum + item.count, 0);
  const maxCount = Math.max(...data.map((d) => d.count), 1);

  const rangeColors: Record<string, string> = {
    '90-100%': 'bg-green-500',
    '80-89%': 'bg-blue-500',
    '70-79%': 'bg-yellow-500',
    '60-69%': 'bg-orange-500',
    '50-59%': 'bg-red-500',
    '0-49%': 'bg-gray-500',
  };

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">Confidence Distribution</h3>
      <div className="space-y-3">
        {data.map((item) => (
          <div key={item.range}>
            <div className="flex justify-between items-center mb-1">
              <span className="text-sm font-medium">{item.range}</span>
              <span className="text-sm text-gray-600">
                {item.count.toLocaleString()} ({item.percentage.toFixed(1)}%)
              </span>
            </div>
            <div className="h-4 bg-gray-200 rounded-full overflow-hidden">
              <div
                className={`h-full ${rangeColors[item.range] || 'bg-gray-500'} transition-all`}
                style={{ width: `${(item.count / maxCount) * 100}%` }}
              />
            </div>
          </div>
        ))}
      </div>
      <div className="mt-4 pt-4 border-t">
        <div className="flex justify-between items-center">
          <span className="text-sm font-medium">Total Detections</span>
          <span className="text-lg font-bold">{totalCount.toLocaleString()}</span>
        </div>
      </div>
    </div>
  );
}
