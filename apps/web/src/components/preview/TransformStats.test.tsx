import { render, screen } from '@testing-library/react';
import TransformStats from './TransformStats';

describe('TransformStats', () => {
  it('displays transformation statistics', () => {
    const stats = {
      total_entities: 10,
      transformed_count: 8,
      skipped_count: 2,
    };
    render(<TransformStats stats={stats} />);
    
    expect(screen.getByText('10')).toBeInTheDocument();
    expect(screen.getByText('8')).toBeInTheDocument();
    expect(screen.getByText('2')).toBeInTheDocument();
  });

  it('calculates transformation rate correctly', () => {
    const stats = {
      total_entities: 10,
      transformed_count: 8,
      skipped_count: 2,
    };
    render(<TransformStats stats={stats} />);
    
    expect(screen.getByText('80%')).toBeInTheDocument();
  });

  it('handles zero entities', () => {
    const stats = {
      total_entities: 0,
      transformed_count: 0,
      skipped_count: 0,
    };
    render(<TransformStats stats={stats} />);
    
    expect(screen.getByText('0%')).toBeInTheDocument();
  });
});
