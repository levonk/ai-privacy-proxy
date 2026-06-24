'use client';

interface TransformChartProps {
  data: {
    mode: string;
    count: number;
  }[];
  isLoading: boolean;
}

export default function TransformChart({ data, isLoading }: TransformChartProps) {
  if (isLoading) {
    return (
      <div className="border rounded-lg p-4">
        <h3 className="text-lg font-semibold mb-3">Transformation Statistics</h3>
        <div className="h-64 bg-gray-100 rounded animate-pulse"></div>
      </div>
    );
  }

  const totalCount = data.reduce((sum, item) => sum + item.count, 0);
  const maxCount = Math.max(...data.map((d) => d.count), 1);

  const colors = [
    'bg-blue-500',
    'bg-green-500',
    'bg-purple-500',
    'bg-orange-500',
    'bg-pink-500',
    'bg-cyan-500',
  ];

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">Transformation Statistics</h3>
      <div className="space-y-3">
        {data.map((item, index) => (
          <div key={item.mode}>
            <div className="flex justify-between items-center mb-1">
              <span className="text-sm font-medium capitalize">{item.mode}</span>
              <span className="text-sm text-gray-600">
                {item.count.toLocaleString()} ({totalCount > 0 ? ((item.count / totalCount) * 100).toFixed(1) : 0}%)
              </span>
            </div>
            <div className="h-4 bg-gray-200 rounded-full overflow-hidden">
              <div
                className={`h-full ${colors[index % colors.length]} transition-all`}
                style={{ width: `${(item.count / maxCount) * 100}%` }}
              />
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
