'use client';

interface ConfidenceDisplayProps {
  confidence: number;
}

export default function ConfidenceDisplay({ confidence }: ConfidenceDisplayProps) {
  const percentage = Math.round(confidence * 100);
  const getColor = () => {
    if (percentage >= 80) return 'bg-green-500';
    if (percentage >= 60) return 'bg-yellow-500';
    if (percentage >= 40) return 'bg-orange-500';
    return 'bg-red-500';
  };

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">Detection Confidence</h3>
      <div className="flex items-center space-x-4">
        <div className="flex-1">
          <div className="h-4 bg-gray-200 rounded-full overflow-hidden">
            <div
              className={`h-full ${getColor()} transition-all duration-300`}
              style={{ width: `${percentage}%` }}
            />
          </div>
        </div>
        <span className="text-2xl font-bold">{percentage}%</span>
      </div>
      <p className="text-sm text-gray-600 mt-2">
        {percentage >= 80
          ? 'High confidence detection'
          : percentage >= 60
          ? 'Moderate confidence detection'
          : 'Low confidence detection'}
      </p>
    </div>
  );
}
