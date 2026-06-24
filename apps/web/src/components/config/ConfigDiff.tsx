import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';

interface DiffChange {
  path: string;
  type: 'added' | 'removed' | 'modified';
  oldValue?: any;
  newValue?: any;
}

interface ConfigDiffProps {
  before: any;
  after: any;
  onApply?: () => void;
  onDiscard?: () => void;
}

export function ConfigDiff({ before, after, onApply, onDiscard }: ConfigDiffProps) {
  const computeDiff = (obj1: any, obj2: any, path = ''): DiffChange[] => {
    const changes: DiffChange[] = [];

    // Check for removed keys
    for (const key in obj1) {
      if (!(key in obj2)) {
        changes.push({
          path: path ? `${path}.${key}` : key,
          type: 'removed',
          oldValue: obj1[key],
        });
      }
    }

    // Check for added and modified keys
    for (const key in obj2) {
      const currentPath = path ? `${path}.${key}` : key;

      if (!(key in obj1)) {
        changes.push({
          path: currentPath,
          type: 'added',
          newValue: obj2[key],
        });
      } else if (JSON.stringify(obj1[key]) !== JSON.stringify(obj2[key])) {
        if (typeof obj1[key] === 'object' && typeof obj2[key] === 'object' && obj1[key] !== null && obj2[key] !== null) {
          // Recursively diff nested objects
          changes.push(...computeDiff(obj1[key], obj2[key], currentPath));
        } else {
          changes.push({
            path: currentPath,
            type: 'modified',
            oldValue: obj1[key],
            newValue: obj2[key],
          });
        }
      }
    }

    return changes;
  };

  const changes = computeDiff(before, after);
  const addedChanges = changes.filter((c) => c.type === 'added');
  const removedChanges = changes.filter((c) => c.type === 'removed');
  const modifiedChanges = changes.filter((c) => c.type === 'modified');

  const formatValue = (value: any): string => {
    if (value === null) return 'null';
    if (value === undefined) return 'undefined';
    if (typeof value === 'object') {
      return JSON.stringify(value, null, 2);
    }
    return String(value);
  };

  const ChangeItem = ({ change }: { change: DiffChange }) => (
    <div className="p-3 rounded-lg border">
      <div className="flex items-center justify-between mb-2">
        <code className="text-sm font-mono">{change.path}</code>
        <Badge
          variant={
            change.type === 'added'
              ? 'default'
              : change.type === 'removed'
              ? 'destructive'
              : 'secondary'
          }
        >
          {change.type}
        </Badge>
      </div>
      <div className="space-y-1 text-sm">
        {change.oldValue !== undefined && (
          <div className="bg-red-50 p-2 rounded">
            <span className="text-red-600 font-semibold">Old:</span>
            <pre className="mt-1 text-xs overflow-x-auto">{formatValue(change.oldValue)}</pre>
          </div>
        )}
        {change.newValue !== undefined && (
          <div className="bg-green-50 p-2 rounded">
            <span className="text-green-600 font-semibold">New:</span>
            <pre className="mt-1 text-xs overflow-x-auto">{formatValue(change.newValue)}</pre>
          </div>
        )}
      </div>
    </div>
  );

  if (changes.length === 0) {
    return (
      <Card>
        <CardHeader>
          <CardTitle>Configuration Diff</CardTitle>
          <CardDescription>No changes detected</CardDescription>
        </CardHeader>
        <CardContent>
          <p className="text-sm text-muted-foreground">
            The configurations are identical.
          </p>
        </CardContent>
      </Card>
    );
  }

  return (
    <Card>
      <CardHeader>
        <div className="flex items-center justify-between">
          <div>
            <CardTitle>Configuration Diff</CardTitle>
            <CardDescription>
              {changes.length} change{changes.length !== 1 ? 's' : ''} detected
            </CardDescription>
          </div>
          <div className="flex gap-2">
            {onDiscard && (
              <Button variant="outline" onClick={onDiscard}>
                Discard
              </Button>
            )}
            {onApply && (
              <Button onClick={onApply}>Apply Changes</Button>
            )}
          </div>
        </div>
      </CardHeader>
      <CardContent>
        <Tabs defaultValue="all" className="w-full">
          <TabsList className="grid w-full grid-cols-4">
            <TabsTrigger value="all">
              All ({changes.length})
            </TabsTrigger>
            <TabsTrigger value="added">
              Added ({addedChanges.length})
            </TabsTrigger>
            <TabsTrigger value="removed">
              Removed ({removedChanges.length})
            </TabsTrigger>
            <TabsTrigger value="modified">
              Modified ({modifiedChanges.length})
            </TabsTrigger>
          </TabsList>

          <TabsContent value="all" className="mt-4 space-y-3">
            {changes.map((change, index) => (
              <ChangeItem key={index} change={change} />
            ))}
          </TabsContent>

          <TabsContent value="added" className="mt-4 space-y-3">
            {addedChanges.length === 0 ? (
              <p className="text-sm text-muted-foreground">No additions.</p>
            ) : (
              addedChanges.map((change, index) => (
                <ChangeItem key={index} change={change} />
              ))
            )}
          </TabsContent>

          <TabsContent value="removed" className="mt-4 space-y-3">
            {removedChanges.length === 0 ? (
              <p className="text-sm text-muted-foreground">No removals.</p>
            ) : (
              removedChanges.map((change, index) => (
                <ChangeItem key={index} change={change} />
              ))
            )}
          </TabsContent>

          <TabsContent value="modified" className="mt-4 space-y-3">
            {modifiedChanges.length === 0 ? (
              <p className="text-sm text-muted-foreground">No modifications.</p>
            ) : (
              modifiedChanges.map((change, index) => (
                <ChangeItem key={index} change={change} />
              ))
            )}
          </TabsContent>
        </Tabs>
      </CardContent>
    </Card>
  );
}
