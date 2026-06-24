import { Slider } from '@/components/ui/slider';
import { Label } from '@/components/ui/label';
import { Badge } from '@/components/ui/badge';

interface ConfidenceThresholdProps {
  value: number; // 0.0 to 1.0
  onChange: (value: number) => void;
  label?: string;
  description?: string;
  min?: number;
  max?: number;
  step?: number;
  disabled?: boolean;
}

export function ConfidenceThreshold({
  value,
  onChange,
  label = 'Confidence Threshold',
  description = 'Minimum confidence score to consider a detection valid',
  min = 0,
  max = 1,
  step = 0.05,
  disabled = false,
}: ConfidenceThresholdProps) {
  const percentage = Math.round(value * 100);

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <Label htmlFor="confidence-threshold">{label}</Label>
        <Badge variant="secondary">{percentage}%</Badge>
      </div>
      <Slider
        id="confidence-threshold"
        value={[value * 100]}
        onValueChange={([newValue]) => onChange(newValue / 100)}
        min={min * 100}
        max={max * 100}
        step={step * 100}
        disabled={disabled}
        className="w-full"
      />
      {description && (
        <p className="text-sm text-muted-foreground">{description}</p>
      )}
      <div className="flex justify-between text-xs text-muted-foreground">
        <span>Strict ({Math.round(min * 100)}%)</span>
        <span>Lenient ({Math.round(max * 100)}%)</span>
      </div>
    </div>
  );
}
