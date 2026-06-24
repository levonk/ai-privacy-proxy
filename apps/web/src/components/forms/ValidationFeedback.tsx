import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { ValidationResult, ValidationError } from '@/lib/validation';

interface ValidationFeedbackProps {
  validation: ValidationResult;
  showSummary?: boolean;
  showDetails?: boolean;
  fieldFilter?: string;
}

export function ValidationFeedback({
  validation,
  showSummary = true,
  showDetails = true,
  fieldFilter,
}: ValidationFeedbackProps) {
  const errors = validation.errors.filter((e) => e.severity === 'error');
  const warnings = validation.errors.filter((e) => e.severity === 'warning');

  const filteredErrors = fieldFilter
    ? errors.filter((e) => e.field.startsWith(fieldFilter))
    : errors;

  const filteredWarnings = fieldFilter
    ? warnings.filter((e) => e.field.startsWith(fieldFilter))
    : warnings;

  const getFieldName = (field: string): string => {
    // Convert field names to human-readable format
    return field
      .replace(/_/g, ' ')
      .replace(/\[(\d+)\]/g, '[$1]')
      .split('.')
      .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
      .join(' > ');
  };

  const ErrorItem = ({ error }: { error: ValidationError }) => (
    <div className="flex items-start gap-2 p-2 bg-destructive/10 rounded-md">
      <div className="flex-shrink-0 w-2 h-2 rounded-full bg-destructive mt-2" />
      <div className="flex-1">
        <p className="text-sm font-medium text-destructive">{getFieldName(error.field)}</p>
        <p className="text-sm text-destructive/80">{error.message}</p>
      </div>
    </div>
  );

  const WarningItem = ({ error }: { error: ValidationError }) => (
    <div className="flex items-start gap-2 p-2 bg-yellow-500/10 rounded-md">
      <div className="flex-shrink-0 w-2 h-2 rounded-full bg-yellow-500 mt-2" />
      <div className="flex-1">
        <p className="text-sm font-medium text-yellow-700">{getFieldName(error.field)}</p>
        <p className="text-sm text-yellow-600">{error.message}</p>
      </div>
    </div>
  );

  if (showSummary && filteredErrors.length === 0 && filteredWarnings.length === 0) {
    return (
      <Alert className="bg-green-500/10 border-green-500/20">
        <AlertTitle className="text-green-700">Configuration Valid</AlertTitle>
        <AlertDescription className="text-green-600">
          No validation errors or warnings found.
        </AlertDescription>
      </Alert>
    );
  }

  return (
    <div className="space-y-4">
      {showSummary && (filteredErrors.length > 0 || filteredWarnings.length > 0) && (
        <Alert variant={filteredErrors.length > 0 ? 'destructive' : 'default'}>
          <AlertTitle>
            {filteredErrors.length > 0 ? 'Validation Issues Found' : 'Warnings'}
          </AlertTitle>
          <AlertDescription>
            {filteredErrors.length > 0 && (
              <span className="text-destructive font-semibold">
                {filteredErrors.length} error{filteredErrors.length !== 1 ? 's' : ''}
              </span>
            )}
            {filteredErrors.length > 0 && filteredWarnings.length > 0 && ' • '}
            {filteredWarnings.length > 0 && (
              <span className="text-yellow-600">
                {filteredWarnings.length} warning{filteredWarnings.length !== 1 ? 's' : ''}
              </span>
            )}
          </AlertDescription>
        </Alert>
      )}

      {showDetails && (
        <Card>
          <CardHeader>
            <CardTitle className="text-lg">Validation Details</CardTitle>
            <CardDescription>
              {fieldFilter ? `Showing issues for: ${fieldFilter}` : 'All validation issues'}
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            {filteredErrors.length > 0 && (
              <div className="space-y-2">
                <h4 className="font-semibold text-sm text-destructive">
                  Errors ({filteredErrors.length})
                </h4>
                <div className="space-y-2">
                  {filteredErrors.map((error, index) => (
                    <ErrorItem key={index} error={error} />
                  ))}
                </div>
              </div>
            )}

            {filteredWarnings.length > 0 && (
              <div className="space-y-2">
                <h4 className="font-semibold text-sm text-yellow-700">
                  Warnings ({filteredWarnings.length})
                </h4>
                <div className="space-y-2">
                  {filteredWarnings.map((error, index) => (
                    <WarningItem key={index} error={error} />
                  ))}
                </div>
              </div>
            )}

            {filteredErrors.length === 0 && filteredWarnings.length === 0 && (
              <p className="text-sm text-muted-foreground">No issues to display.</p>
            )}
          </CardContent>
        </Card>
      )}
    </div>
  );
}
