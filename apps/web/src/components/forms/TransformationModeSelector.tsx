import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Label } from '@/components/ui/label';

const TRANSFORMATION_MODES = [
  { value: 'LeaveAlone', label: 'Leave Alone', description: 'Do not transform this PII type' },
  { value: 'HashSubstitution', label: 'Hash Substitution', description: 'Replace with deterministic hash' },
  { value: 'RedactSameLength', label: 'Redact (Same Length)', description: 'Replace with asterisks of same length' },
  { value: 'RedactFixedLength', label: 'Redact (Fixed Length)', description: 'Replace with fixed-length asterisks' },
  { value: 'MaskFirstLast', label: 'Mask First/Last', description: 'Show first and last characters' },
  { value: 'DatePerturbation', label: 'Date Perturbation', description: 'Perturb dates while preserving year' },
  { value: 'CustomPattern', label: 'Custom Pattern', description: 'Use custom regex pattern' },
] as const;

export type TransformationMode = typeof TRANSFORMATION_MODES[number]['value'];

interface TransformationModeSelectorProps {
  value: TransformationMode;
  onChange: (value: TransformationMode) => void;
  label?: string;
  description?: string;
  disabled?: boolean;
}

export function TransformationModeSelector({
  value,
  onChange,
  label = 'Transformation Mode',
  description,
  disabled = false,
}: TransformationModeSelectorProps) {
  const selectedMode = TRANSFORMATION_MODES.find((mode) => mode.value === value);

  return (
    <div className="space-y-2">
      <Label htmlFor="transformation-mode">{label}</Label>
      <Select
        value={value}
        onValueChange={onChange}
        disabled={disabled}
      >
        <SelectTrigger id="transformation-mode">
          <SelectValue placeholder="Select transformation mode" />
        </SelectTrigger>
        <SelectContent>
          {TRANSFORMATION_MODES.map((mode) => (
            <SelectItem key={mode.value} value={mode.value}>
              <div className="flex flex-col">
                <span className="font-medium">{mode.label}</span>
                <span className="text-xs text-muted-foreground">{mode.description}</span>
              </div>
            </SelectItem>
          ))}
        </SelectContent>
      </Select>
      {description && (
        <p className="text-sm text-muted-foreground">{description}</p>
      )}
      {selectedMode && (
        <p className="text-sm text-muted-foreground">
          {selectedMode.description}
        </p>
      )}
    </div>
  );
}
