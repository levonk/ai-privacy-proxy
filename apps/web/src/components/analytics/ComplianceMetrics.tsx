'use client';

interface ComplianceMetricsProps {
  metrics: {
    overallScore: number;
    gdprCompliant: boolean;
    hipaaCompliant: boolean;
    pciDssCompliant: boolean;
  };
  isLoading: boolean;
}

export default function ComplianceMetrics({ metrics, isLoading }: ComplianceMetricsProps) {
  if (isLoading) {
    return (
      <div className="border rounded-lg p-4">
        <h3 className="text-lg font-semibold mb-3">Compliance Status</h3>
        <div className="h-64 bg-gray-100 rounded animate-pulse"></div>
      </div>
    );
  }

  const getScoreColor = (score: number) => {
    if (score >= 90) return 'text-green-600';
    if (score >= 70) return 'text-yellow-600';
    return 'text-red-600';
  };

  const getScoreBackground = (score: number) => {
    if (score >= 90) return 'bg-green-500';
    if (score >= 70) return 'bg-yellow-500';
    return 'bg-red-500';
  };

  const complianceItems = [
    { name: 'GDPR', compliant: metrics.gdprCompliant },
    { name: 'HIPAA', compliant: metrics.hipaaCompliant },
    { name: 'PCI DSS', compliant: metrics.pciDssCompliant },
  ];

  return (
    <div className="border rounded-lg p-4">
      <h3 className="text-lg font-semibold mb-3">Compliance Status</h3>
      
      <div className="mb-4">
        <div className="flex justify-between items-center mb-2">
          <span className="text-sm font-medium">Overall Score</span>
          <span className={`text-2xl font-bold ${getScoreColor(metrics.overallScore)}`}>
            {metrics.overallScore}%
          </span>
        </div>
        <div className="h-4 bg-gray-200 rounded-full overflow-hidden">
          <div
            className={`h-full ${getScoreBackground(metrics.overallScore)} transition-all`}
            style={{ width: `${metrics.overallScore}%` }}
          />
        </div>
      </div>

      <div className="space-y-2">
        {complianceItems.map((item) => (
          <div
            key={item.name}
            className={`flex items-center justify-between p-2 rounded ${
              item.compliant ? 'bg-green-50' : 'bg-red-50'
            }`}
          >
            <span className="text-sm font-medium">{item.name}</span>
            <span
              className={`text-sm font-medium ${
                item.compliant ? 'text-green-600' : 'text-red-600'
              }`}
            >
              {item.compliant ? 'Compliant' : 'Non-Compliant'}
            </span>
          </div>
        ))}
      </div>
    </div>
  );
}
