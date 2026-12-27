#[cfg(test)]
mod tests {
    use crate::session::*;
    use crate::model::CheckResult;
    use crate::engine::{Engine, EngineError};
    use crate::model::*;
    use serde_json::Value;
    use std::collections::HashMap;
    use std::path::Path;
    use std::sync::{Arc, Mutex};

    // Minimal mock engine for testing session logic.
    struct MockEngine {
        status: Arc<Mutex<Status>>,
        frames: Arc<Mutex<Vec<FrameRow>>>,
        frame_details: Arc<Mutex<HashMap<u32, FrameDetail>>>,
        filter_valid: Arc<Mutex<HashMap<String, bool>>>,
        load_error: Arc<Mutex<Option<String>>>,
    }

    impl Default for MockEngine {
        fn default() -> Self {
            Self {
                status: Arc::new(Mutex::new(Status {
                    frames: 10,
                    duration: 1.0,
                    filename: Some("mock.pcap".into()),
                    filesize: Some(1234),
                    columns: vec!["No.".into(), "Time".into(), "Protocol".into()],
                    column_info: vec![],
                })),
                frames: Arc::new(Mutex::new((1..=10).map(|num| FrameRow {
                    num,
                    c: vec![num.to_string(), "0.0".into(), "TCP".into()],
                    bg: None,
                    fg: None,
                }).collect())),
                frame_details: Arc::new(Mutex::new(HashMap::new())),
                filter_valid: Arc::new(Mutex::new(HashMap::new())),
                load_error: Arc::new(Mutex::new(None)),
            }
        }
    }

    impl MockEngine {
        fn set_load_error(&self, msg: Option<String>) {
            *self.load_error.lock().unwrap() = msg;
        }

        fn set_filter_valid(&self, filter: &str, valid: bool) {
            self.filter_valid.lock().unwrap().insert(filter.to_string(), valid);
        }

        fn add_frame_detail(&self, num: u32, detail: FrameDetail) {
            self.frame_details.lock().unwrap().insert(num, detail);
        }
    }

    impl Engine for MockEngine {
        fn load(&mut self, _file: &Path) -> Result<(), EngineError> {
            if let Some(err) = &*self.load_error.lock().unwrap() {
                return Err(EngineError::Rpc {
                    method: "load".into(),
                    code: -1,
                    message: err.clone(),
                });
            }
            Ok(())
        }

        fn status(&mut self) -> Result<Status, EngineError> {
            Ok(self.status.lock().unwrap().clone())
        }

        fn analyse(&mut self) -> Result<Analyse, EngineError> {
            Ok(Analyse {
                frames: self.status.lock().unwrap().frames,
                protocols: vec!["TCP".into(), "IP".into()],
                first: 0.0,
                last: 1.0,
            })
        }

        fn frames(&mut self, skip: usize, limit: usize, _filter: &str) -> Result<Vec<FrameRow>, EngineError> {
            let all = self.frames.lock().unwrap();
            let start = skip;
            let end = (start + limit).min(all.len());
            Ok(all[start..end].to_vec())
        }

        fn frame(&mut self, frame: u32) -> Result<FrameDetail, EngineError> {
            if frame == 0 || frame > self.status.lock().unwrap().frames {
                return Err(EngineError::InvalidInput("frame out of range".into()));
            }
            if let Some(detail) = self.frame_details.lock().unwrap().get(&frame) {
                return Ok(detail.clone());
            }
            Ok(FrameDetail {
                frame,
                tree: vec![TreeNode {
                    l: "Mock node".into(),
                    ..Default::default()
                }],
                col: vec![frame.to_string()],
                bytes: vec![0xDE, 0xAD, 0xBE, 0xEF],
                ..Default::default()
            })
        }

        fn check_filter(&mut self, filter: &str) -> Result<CheckResult, EngineError> {
            let valid_map = self.filter_valid.lock().unwrap();
            match valid_map.get(filter) {
                Some(false) => Ok(CheckResult::Invalid("test invalid filter".into())),
                _ => Ok(CheckResult::Ok { warning: None }),
            }
        }

        fn info(&mut self) -> Result<Info, EngineError> {
            Ok(Info::default())
        }

        fn follow(&mut self, _follow: &str, _filter: &str, _sub_stream: Option<u32>) -> Result<FollowResult, EngineError> {
            Ok(FollowResult::default())
        }

        fn tap(&mut self, _taps: &[String], _filter: &str) -> Result<Value, EngineError> {
            Ok(Value::Null)
        }

        fn iograph(&mut self, _params: Value) -> Result<Value, EngineError> {
            Ok(Value::Null)
        }

        fn intervals(&mut self, _interval: Option<u32>, _filter: &str) -> Result<Value, EngineError> {
            Ok(Value::Null)
        }

        fn complete(&mut self, _field: Option<&str>, _pref: Option<&str>) -> Result<Value, EngineError> {
            Ok(Value::Null)
        }

        fn set_comment(&mut self, _frame: u32, _comment: &str) -> Result<(), EngineError> {
            Ok(())
        }
    }

    #[test]
    fn test_session_open_file() {
        let engine = Box::new(MockEngine::default());
        let mut session = Session::new(engine);
        session.state.view = View::Files;
        let result = session.open_file("/work/test.pcap");
        assert!(result.is_ok(), "open should succeed");
        assert_eq!(session.state.view, View::Packets);
        assert_eq!(session.state.total_frames(), 10);
        assert!(session.state.page.rows.len() <= DEFAULT_PAGE_SIZE);
        assert_eq!(session.state.page.rows[0].num, 1);
        assert_eq!(session.state.selection.frame, Some(1));
        assert!(session.state.selection.detail.is_some());
    }

    #[test]
    fn test_session_clear_filter_resets_page_and_selection() {
        let mock = MockEngine::default();
        mock.set_filter_valid("tcp", true);
        let engine = Box::new(mock);
        let mut session = Session::new(engine);
        session.open_file("/work/test.pcap").unwrap();
        session.apply_filter("tcp").unwrap();
        session.state.page.offset = 4;
        session.state.selection.frame = Some(7);
        session.clear_filter().unwrap();
        assert_eq!(session.state.applied_filter, "");
        assert_eq!(session.state.page.offset, 0);
        assert_eq!(session.state.filter_state, FilterState::Valid);
        assert_eq!(session.state.selection.frame, Some(1));
        assert_eq!(session.state.page.rows[0].num, 1);
    }

    #[test]
    fn test_select_byte_links_to_deepest_field() {
        let mock = MockEngine::default();
        mock.add_frame_detail(
            1,
            FrameDetail {
                frame: 1,
                tree: vec![TreeNode {
                    l: "Frame".into(),
                    hit: Some([0, 10]),
                    children: Some(vec![TreeNode {
                        l: "Field".into(),
                        fn_: Some("test.field".into()),
                        hit: Some([3, 4]),
                        appendix: Some([8, 2]),
                        ..Default::default()
                    }]),
                    ..Default::default()
                }],
                bytes: (0..10).collect(),
                ..Default::default()
            },
        );
        let mut session = Session::new(Box::new(mock));
        session.open_file("/work/test.pcap").unwrap();
        assert_eq!(session.state.selection.frame, Some(1));
        assert!(session.select_byte(4));
        let field = session.state.selection.selected_field.as_ref().expect("selected field");
        assert_eq!(field.path, vec![0, 0]);
        assert_eq!(field.label, "Field");
        assert_eq!(field.range, Some((3, 4)));
        assert_eq!(field.appendix, Some((8, 2)));
        assert_eq!(session.state.byte_highlights(), vec![(3, 4), (8, 2)]);
        assert!(session.state.selection.expanded.contains(&vec![0]));
        assert!(session.state.visible_tree().iter().any(|r| r.path == vec![0, 0]));
    }

    #[test]
    fn test_session_open_file_error() {
        let mock = MockEngine::default();
        mock.set_load_error(Some("file not found".into()));
        let engine = Box::new(mock);
        let mut session = Session::new(engine);
        let result = session.open_file("/work/does-not-exist.pcap");
        assert!(result.is_err());
        assert!(matches!(session.state.error, Some(UiError::Load(_))));
    }

    #[test]
    fn test_session_apply_filter_valid() {
        let mock = MockEngine::default();
        let engine = Box::new(mock);
        let mut session = Session::new(engine);
        session.open_file("/work/test.pcap").unwrap();
        let outcome = session.apply_filter("tcp").unwrap();
        assert!(matches!(outcome, FilterOutcome::Applied { .. }));
        assert_eq!(session.state.applied_filter, "tcp");
    }

    #[test]
    fn test_session_apply_filter_invalid() {
        let mock = MockEngine::default();
        mock.set_filter_valid("bogus==", false);
        let engine = Box::new(mock);
        let mut session = Session::new(engine);
        session.open_file("/work/test.pcap").unwrap();
        let outcome = session.apply_filter("bogus==").unwrap();
        assert!(matches!(outcome, FilterOutcome::Invalid(_)));
        assert!(session.state.filter_state.is_invalid());
        assert_eq!(session.state.applied_filter, "");
    }

    #[test]
    fn test_session_select_frame() {
        let mock = MockEngine::default();
        let engine = Box::new(mock);
        let mut session = Session::new(engine);
        session.open_file("/work/test.pcap").unwrap();
        let result = session.select_frame(1);
        assert!(result.is_ok());
        assert_eq!(session.state.selection.frame, Some(1));
        assert!(session.state.selection.detail.is_some());
    }

    #[test]
    fn test_session_select_frame_out_of_range() {
        let mock = MockEngine::default();
        let engine = Box::new(mock);
        let mut session = Session::new(engine);
        session.open_file("/work/test.pcap").unwrap();
        let result = session.select_frame(999);
        assert!(result.is_err());
        assert!(matches!(session.state.error, Some(UiError::InvalidFrame(_))));
    }

    #[test]
    fn test_session_toggle_theme() {
        let engine = Box::new(MockEngine::default());
        let mut session = Session::new(engine);
        assert_eq!(session.state.theme, Theme::Dark);
        session.toggle_theme();
        assert_eq!(session.state.theme, Theme::Light);
        session.toggle_theme();
        assert_eq!(session.state.theme, Theme::Dark);
    }

    #[test]
    fn test_flatten_tree() {
        let detail = FrameDetail {
            frame: 1,
            tree: vec![TreeNode {
                l: "Root".into(),
                f: Some("frame".into()),
                fn_: Some("frame".into()),
                children: Some(vec![
                    TreeNode {
                        l: "Child A".into(),
                        f: Some("frame.a".into()),
                        fn_: Some("frame.a".into()),
                        ..Default::default()
                    },
                    TreeNode {
                        l: "Child B".into(),
                        f: Some("frame.b".into()),
                        fn_: Some("frame.b".into()),
                        children: Some(vec![TreeNode {
                            l: "Grandchild".into(),
                            ..Default::default()
                        }]),
                        ..Default::default()
                    },
                ]),
                ..Default::default()
            }],
            ..Default::default()
        };
        let engine = Box::new(MockEngine::default());
        let mut session = Session::new(engine);
        session.open_file("/work/test.pcap").unwrap();
        session.state.selection.detail = Some(detail);
        session.state.selection.expanded.insert(vec![0]);
        let rows = session.state.visible_tree();
        assert_eq!(rows.len(), 3); // Root + 2 direct children, grandchild hidden
        assert_eq!(rows[0].depth, 0);
        assert_eq!(rows[1].depth, 1);
        assert_eq!(rows[2].depth, 1);
        assert_eq!(rows[0].label, "Root");
        assert_eq!(rows[1].label, "Child A");
        assert_eq!(rows[2].label, "Child B");
    }
}
