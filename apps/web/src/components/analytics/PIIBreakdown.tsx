'use client';

interface PIIBreakdownProps {
  data: {
    type: string;
    count: number;
    percentage: number;
  }[];
  isLoading: boolean;
}

export default function PIIBreakdown({ data, isLoading }: PIIBreakdownProps) {
  if (isLoading) {
    return (
      <div className="border rounded-lg p-4">
        <h3 className="text-lg font-semibold mb-3">PII Type Breakdown</h3>
        <div className="h-64 bg-gray-100 rounded animate-pulse"></div>
      </div>
    );
  }

  const totalCount = data.reduce((sum, item) => sum + item.count, 0);
  const maxCount = Math.max(...data.map((d) => d.count), 1);

  const typeColors: Record<string, string> = {
    EMAIL: 'bg-blue-500',
    PHONE: 'bg-green-500',
    SSN: 'bg-red-500',
    CREDIT_CARD: 'bg-purple-500',
    DATE: 'bg-orange-500',
    ADDRESS: 'bg-pink-500',
    NAME: 'bg-cyan-500',
    URL: 'bg-indigo-500',
    IP_ADDRESS: 'bg-yellow-500',
  };

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">PII Type Breakdown</h3>
      <div className="space-y-3">
        {data.map((item) => (
          <div key={item.type}>
            <div className="flex justify-between items-center mb-1">
              <span className="text-sm font-medium">{item.type}</span>
              <span className="text-sm text-gray-600">
                {item.count.toLocaleString()} ({item.percentage.toFixed(1)}%)
              </span>
            </div>
            <div className="h-4 bg-gray-200 rounded-full overflow-hidden">
              <div
                className={`h-full ${typeColors[item.type] || 'bg-gray-500'} transition-all`}
                style={{ width: `${(item.count / maxCount) * 100}%` }}
              />
            </div>
          </div>
        ))}
      </div>
      <div className="mt-4 pt-4 border-t">
        <div className="flex justify-between items-center">
          <span className="text-sm font-medium">Total PII Detected</span>
          <span className="text-lg font-bold">{totalCount.toLocaleString()}</span>
        </div>
      </div>
    </div>
  );
}
