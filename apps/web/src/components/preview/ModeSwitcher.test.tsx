import { render, screen, fireEvent } from '@testing-library/react';
import ModeSwitcher from './ModeSwitcher';

describe('ModeSwitcher', () => {
  it('renders all transformation modes', () => {
    render(<ModeSwitcher currentMode="redact" onModeChange={() => {}} />);
    
    expect(screen.getByText('Redact')).toBeInTheDocument();
    expect(screen.getByText('Mask')).toBeInTheDocument();
    expect(screen.getByText('Hash')).toBeInTheDocument();
    expect(screen.getByText('Tokenize')).toBeInTheDocument();
    expect(screen.getByText('Fictitious')).toBeInTheDocument();
    expect(screen.getByText('None')).toBeInTheDocument();
  });

  it('highlights current mode', () => {
    render(<ModeSwitcher currentMode="redact" onModeChange={() => {}} />);
    
    const redactButton = screen.getByText('Redact').closest('button');
    expect(redactButton).toHaveClass('border-blue-500');
  });

  it('calls onModeChange when mode is clicked', () => {
    const handleChange = jest.fn();
    render(<ModeSwitcher currentMode="redact" onModeChange={handleChange} />);
    
    fireEvent.click(screen.getByText('Mask'));
    expect(handleChange).toHaveBeenCalledWith('mask');
  });
});
