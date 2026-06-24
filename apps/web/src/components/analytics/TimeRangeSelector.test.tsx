import { render, screen, fireEvent } from '@testing-library/react';
import TimeRangeSelector from './TimeRangeSelector';

describe('TimeRangeSelector', () => {
  it('renders all time range options', () => {
    render(<TimeRangeSelector currentRange="24h" onRangeChange={() => {}} />);
    
    expect(screen.getByText('1 Hour')).toBeInTheDocument();
    expect(screen.getByText('24 Hours')).toBeInTheDocument();
    expect(screen.getByText('7 Days')).toBeInTheDocument();
    expect(screen.getByText('30 Days')).toBeInTheDocument();
    expect(screen.getByText('90 Days')).toBeInTheDocument();
  });

  it('calls onRangeChange when option is selected', () => {
    const handleChange = jest.fn();
    render(<TimeRangeSelector currentRange="24h" onRangeChange={handleChange} />);
    
    const select = screen.getByRole('combobox');
    fireEvent.change(select, { target: { value: '7d' } });
    
    expect(handleChange).toHaveBeenCalledWith('7d');
  });

  it('displays current range as selected', () => {
    render(<TimeRangeSelector currentRange="24h" onRangeChange={() => {}} />);
    
    const select = screen.getByRole('combobox') as HTMLSelectElement;
    expect(select.value).toBe('24h');
  });
});
