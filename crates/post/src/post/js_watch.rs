//! Wall-clock watch and Boa host hooks for post script evaluation (#8341).
//!
//! Provenance: original resource-limit guard for our sandboxed Boa host.

use super::super::PostError;
use boa_engine::context::HostHooks;
use boa_engine::realm::Realm;
use boa_engine::{Context, JsNativeError, JsResult, JsString, JsValue};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Default wall-clock cap for loading and evaluating one post script.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_millis(2_000);
/// Default shared wall-clock cap for scanning a folder of user posts.
pub const LISTING_TIMEOUT: Duration = Duration::from_millis(3_000);

/// Built-in wrappers capping single-call allocations/sorts that bypass Boa's loop limit.
pub(crate) const BUILTIN_GUARDS_JS: &str = r#"
(function () {
  var _origRepeat = String.prototype.repeat;
  String.prototype.repeat = function (count) {
    var n = Number(count);
    if (!isFinite(n) || n < 0 || n >= 2147483648) return _origRepeat.call(this, count);
    var c = Math.floor(n);
    if (this.length * c > 1048576) {
      throw new RangeError("post script string repeat limit exceeded: max 1048576 bytes");
    }
    if (typeof __camWatchCheck === "function") __camWatchCheck();
    return _origRepeat.call(this, count);
  };
  var _origJoin = Array.prototype.join;
  Array.prototype.join = function () {
    if (this.length > 131072) {
      throw new RangeError("post script array join limit exceeded: max 131072 items");
    }
    if (typeof __camWatchCheck === "function") __camWatchCheck();
    var res = _origJoin.apply(this, arguments);
    if (res.length > 4194304) {
      throw new RangeError("post script array join byte limit exceeded: max 4194304 bytes");
    }
    return res;
  };
  var _origSort = Array.prototype.sort;
  Array.prototype.sort = function () {
    if (this.length > 16384) {
      throw new RangeError("post script array sort limit exceeded: max 16384 items");
    }
    if (typeof __camWatchCheck === "function") __camWatchCheck();
    return _origSort.apply(this, arguments);
  };
  if (typeof Array.prototype.toSorted === "function") {
    var _origToSorted = Array.prototype.toSorted;
    Array.prototype.toSorted = function () {
      if (this.length > 16384) {
        throw new RangeError("post script array sort limit exceeded: max 16384 items");
      }
      if (typeof __camWatchCheck === "function") __camWatchCheck();
      return _origToSorted.apply(this, arguments);
    };
  }
})();
"#;

#[derive(Debug)]
struct WatchState {
    #[cfg(not(target_arch = "wasm32"))]
    deadline: std::time::Instant,
    deadline_active: AtomicBool,
    stop: AtomicBool,
    reason: String,
}

impl WatchState {
    fn check(&self) -> Result<(), String> {
        if self.stop.load(Ordering::Relaxed) {
            return Err(self.reason.clone());
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.deadline_active.load(Ordering::Relaxed) && std::time::Instant::now() >= self.deadline {
            self.stop.store(true, Ordering::Relaxed);
            return Err(self.reason.clone());
        }
        Ok(())
    }
}

/// Shared deadline and stop switch for one or many [`super::Script`] runs.
#[derive(Clone, Debug)]
pub struct ScriptWatch {
    inner: Arc<WatchState>,
}

impl Default for ScriptWatch {
    fn default() -> Self {
        Self::with_timeout(DEFAULT_TIMEOUT)
    }
}

impl ScriptWatch {
    /// Start a watch that trips once `timeout` elapses.
    #[must_use]
    pub fn with_timeout(timeout: Duration) -> Self {
        Self {
            inner: Arc::new(WatchState {
                #[cfg(not(target_arch = "wasm32"))]
                deadline: std::time::Instant::now() + timeout,
                deadline_active: AtomicBool::new(true),
                stop: AtomicBool::new(false),
                reason: format!("post script exceeded the {} ms evaluation limit", timeout.as_millis()),
            }),
        }
    }

    /// Clear the wall-clock deadline after top-level evaluation while keeping explicit `stop()` armed.
    pub fn clear_timeout(&self) {
        self.inner.deadline_active.store(false, Ordering::Relaxed);
    }

    /// Trip the watch explicitly (a stop hook from a background caller).
    pub fn stop(&self) {
        self.inner.stop.store(true, Ordering::Relaxed);
    }

    /// True if the stop hook was tripped or the deadline has passed.
    #[must_use]
    pub fn is_stopped(&self) -> bool {
        self.inner.check().is_err()
    }

    /// Return `Err` if stopped or expired.
    pub fn check(&self) -> Result<(), PostError> {
        self.inner.check().map_err(PostError::Script)
    }

    pub(crate) fn enter(&self) -> WatchGuard {
        let prev = ACTIVE.with(|cell| cell.replace(Some(Arc::clone(&self.inner))));
        WatchGuard { prev }
    }
}

pub(crate) struct WatchGuard {
    prev: Option<Arc<WatchState>>,
}

impl Drop for WatchGuard {
    fn drop(&mut self) {
        let prev = self.prev.take();
        ACTIVE.with(|cell| {
            let _ = cell.replace(prev);
        });
    }
}

thread_local! {
    static ACTIVE: RefCell<Option<Arc<WatchState>>> = const { RefCell::new(None) };
}

fn active_check() -> Result<(), String> {
    ACTIVE.with(|cell| match cell.borrow().as_ref() {
        Some(state) => state.check(),
        None => Ok(()),
    })
}

/// Registered as `__camWatchCheck()` in the Boa context.
pub(crate) fn host_check(_: &JsValue, _: &[JsValue], _: &mut Context) -> JsResult<JsValue> {
    match active_check() {
        Ok(()) => Ok(JsValue::undefined()),
        Err(why) => Err(JsNativeError::error().with_message(why).into()),
    }
}

/// Host hooks that check the active watch and refuse dynamic JS compilation.
#[derive(Debug)]
pub(crate) struct WatchHooks;

impl HostHooks for WatchHooks {
    fn ensure_can_compile_strings(
        &self,
        _realm: Realm,
        _parameters: &[JsString],
        _body: &JsString,
        _direct: bool,
        _context: &mut Context,
    ) -> JsResult<()> {
        if let Err(why) = active_check() {
            return Err(JsNativeError::error().with_message(why).into());
        }
        Err(JsNativeError::eval()
            .with_message("dynamic code compilation is disabled in post scripts")
            .into())
    }
}

pub(crate) fn check_bytes(kind: &str, items: &[String], per_item: usize, total_cap: usize, op: Option<&str>) -> Result<(), PostError> {
    let suffix = op.map_or_else(String::new, |o| format!(", operation {o}"));
    let mut total = 0usize;
    for item in items {
        if item.len() > per_item {
            return Err(PostError::Script(format!("{kind} byte limit exceeded: item limit {per_item}, reached {}{suffix}", item.len())));
        }
        total = total.saturating_add(item.len());
        if total > total_cap {
            return Err(PostError::Script(format!("{kind} byte limit exceeded: limit {total_cap}, reached {total}{suffix}")));
        }
    }
    Ok(())
}
