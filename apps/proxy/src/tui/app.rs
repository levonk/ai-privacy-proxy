use crate::tui::config::TuiConfig;
use crate::tui::detection::DetectionWidget;
use crate::tui::error::{TuiError, TuiResult};
use crate::tui::layout::TuiLayout;
use crate::tui::navigation::{NavigationAction, NavigationHandler};
use crate::tui::performance::PerformanceWidget;
use crate::tui::realtime::RealtimeUpdater;
use crate::tui::stats::StatsWidget;
use crate::tui::theme::TuiTheme;
use crate::tui::transformation::TransformationWidget;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyEvent},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, Stdout};
use std::time::Duration;

pub struct TuiApp {
    config: TuiConfig,
    theme: TuiTheme,
    realtime_updater: RealtimeUpdater,
    show_help: bool,
}

impl TuiApp {
    pub fn new(config: TuiConfig) -> Self {
        Self {
            config,
            theme: TuiTheme::default(),
            realtime_updater: RealtimeUpdater::new(),
            show_help: false,
        }
    }

    pub fn run(&mut self) -> TuiResult<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        let result = self.run_app(&mut terminal);

        disable_raw_mode()?;
        execute!(
            terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )?;
        terminal.show_cursor()?;

        result
    }

    fn run_app(&mut self, terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> TuiResult<()> {
        let tick_rate = Duration::from_millis(self.config.refresh_rate_ms);
        let mut last_tick = std::time::Instant::now();

        loop {
            terminal.draw(|f| self.render(f))?;

            let timeout = tick_rate
                .checked_sub(last_tick.elapsed())
                .unwrap_or_else(|| Duration::from_secs(0));

            if crossterm::event::poll(timeout)? {
                if let Event::Key(key) = event::read()? {
                    let action = NavigationHandler::handle_key_event(key);
                    match action {
                        NavigationAction::Quit => return Ok(()),
                        NavigationAction::Refresh => {
                            self.realtime_updater.fetch_mock_data();
                        }
                        NavigationAction::Help => {
                            self.show_help = !self.show_help;
                        }
                        _ => {}
                    }
                }
            }

            if last_tick.elapsed() >= tick_rate {
                self.realtime_updater.fetch_mock_data();
                last_tick = std::time::Instant::now();
            }
        }
    }

    fn render(&self, frame: &mut ratatui::Frame) {
        let layout = TuiLayout::new(frame.size());

        // Header
        let header = ratatui::widgets::Paragraph::new("Privacy Orchestrator - TUI Analytics")
            .style(self.theme.bold_style())
            .alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(header, layout.header);

        // Footer
        let footer = ratatui::widgets::Paragraph::new("Press 'h' for help, 'q' to quit")
            .style(self.theme.dim_style())
            .alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(footer, layout.footer);

        if self.show_help {
            crate::tui::help::HelpWidget::render(frame, layout.main);
        } else {
            let data = self.realtime_updater.get_data();

            // Stats panel
            let stats_widget = StatsWidget::new(data.stats.clone());
            stats_widget.render(frame, layout.stats);

            // Detection panel
            let detection_widget = DetectionWidget::new(data.detection.clone());
            detection_widget.render(frame, layout.detection);

            // Transformation panel
            let transformation_widget = TransformationWidget::new(data.transformation.clone());
            transformation_widget.render(frame, layout.transformation);

            // Performance panel
            let performance_widget = PerformanceWidget::new(data.performance.clone());
            performance_widget.render(frame, layout.performance);
        }
    }
}
