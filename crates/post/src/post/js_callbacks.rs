//! Pure-JS replacements for callback-taking `Array` built-ins (#8430).
//!
//! Boa 0.21.1's `Script::evaluate_async_with_budget` counts VM steps of the
//! top-level execution loop, not nested runs entered from native built-ins
//! (`Array.prototype.forEach`, `map`, `sort`, etc.). Running the loop in JS
//! keeps callback invocations on the same budgeted VM loop with zero new
//! crate dependencies.
//!
//! Provenance: original ES-spec-faithful JS implementations over Boa's VM.

pub(crate) const CALLBACK_GUARDS_JS: &str = r#"
(function () {
  var _maxSort = 16384;
  var _maxLen = 9007199254740991;
  var _origFrom = Array.from;
  var _invSym = Symbol("camcraft_cb");
  function invoke3(fn, thisArg, a, b, c) {
    if (thisArg === undefined || thisArg === null) {
      return fn(a, b, c);
    }
    var t = Object(thisArg);
    if (Object.isExtensible(t)) {
      t[_invSym] = fn;
      try {
        return t[_invSym](a, b, c);
      } finally {
        delete t[_invSym];
      }
    }
    return fn(a, b, c);
  }
  function def(target, name, fn) {
    Object.defineProperty(target, name, {
      value: fn,
      writable: true,
      enumerable: false,
      configurable: true
    });
  }
  function toObj(v, name) {
    if (v === null || v === undefined) {
      throw new TypeError("Array.prototype." + name + " called on null or undefined");
    }
    return Object(v);
  }
  function toLen(v) {
    var n = Number(v);
    if (isNaN(n) || n <= 0) return 0;
    if (n > _maxLen) return _maxLen;
    return Math.floor(n);
  }
  function requireFn(fn, name) {
    if (typeof fn !== "function") {
      throw new TypeError(name + " callback is not a function");
    }
  }
  function defaultCmp(a, b) {
    var sa = String(a);
    var sb = String(b);
    if (sa < sb) return -1;
    if (sa > sb) return 1;
    return 0;
  }
  function mergeSort(arr, cmp) {
    var n = arr.length;
    if (n <= 1) return arr;
    var work = new Array(n);
    for (var width = 1; width < n; width *= 2) {
      for (var lo = 0; lo < n; lo += 2 * width) {
        var mid = Math.min(lo + width, n);
        var hi = Math.min(lo + 2 * width, n);
        var i = lo, j = mid, k = lo;
        while (i < mid && j < hi) {
          if (cmp(arr[i], arr[j]) <= 0) {
            work[k++] = arr[i++];
          } else {
            work[k++] = arr[j++];
          }
        }
        while (i < mid) work[k++] = arr[i++];
        while (j < hi) work[k++] = arr[j++];
      }
      var tmp = arr;
      arr = work;
      work = tmp;
    }
    return arr;
  }
  function sortItems(obj, len, cmp, isToSorted) {
    if (len > _maxSort) {
      throw new RangeError("post script array sort limit exceeded: max " + _maxSort + " items");
    }
    if (cmp !== undefined && typeof cmp !== "function") {
      throw new TypeError("sort comparator must be a function");
    }
    var fn = cmp === undefined ? defaultCmp : function (a, b) {
      var r = Number(cmp(a, b));
      return isNaN(r) ? 0 : r;
    };
    var vals = [];
    var undefs = 0;
    var holes = 0;
    for (var i = 0; i < len; i++) {
      if (!(i in obj)) {
        if (isToSorted) undefs++; else holes++;
      } else {
        var v = obj[i];
        if (v === undefined) undefs++; else vals.push(v);
      }
    }
    var sorted = mergeSort(vals, fn);
    var out = isToSorted ? new Array(len) : obj;
    var p = 0;
    for (var a = 0; a < sorted.length; a++) out[p++] = sorted[a];
    for (var u = 0; u < undefs; u++) out[p++] = undefined;
    for (var h = 0; h < holes; h++) delete out[p++];
    return out;
  }
  def(Array.prototype, "forEach", function (fn, thisArg) {
    var o = toObj(this, "forEach");
    var len = toLen(o.length);
    requireFn(fn, "forEach");
    for (var k = 0; k < len; k++) {
      if (k in o) invoke3(fn, thisArg, o[k], k, o);
    }
  });
  def(Array.prototype, "map", function (fn, thisArg) {
    var o = toObj(this, "map");
    var len = toLen(o.length);
    requireFn(fn, "map");
    var out = new Array(len);
    for (var k = 0; k < len; k++) {
      if (k in o) out[k] = invoke3(fn, thisArg, o[k], k, o);
    }
    return out;
  });
  def(Array.prototype, "filter", function (fn, thisArg) {
    var o = toObj(this, "filter");
    var len = toLen(o.length);
    requireFn(fn, "filter");
    var out = [];
    for (var k = 0; k < len; k++) {
      if (k in o) {
        var v = o[k];
        if (invoke3(fn, thisArg, v, k, o)) out.push(v);
      }
    }
    return out;
  });
  def(Array.prototype, "some", function (fn, thisArg) {
    var o = toObj(this, "some");
    var len = toLen(o.length);
    requireFn(fn, "some");
    for (var k = 0; k < len; k++) {
      if (k in o && invoke3(fn, thisArg, o[k], k, o)) return true;
    }
    return false;
  });
  def(Array.prototype, "every", function (fn, thisArg) {
    var o = toObj(this, "every");
    var len = toLen(o.length);
    requireFn(fn, "every");
    for (var k = 0; k < len; k++) {
      if (k in o && !invoke3(fn, thisArg, o[k], k, o)) return false;
    }
    return true;
  });
  def(Array.prototype, "find", function (fn, thisArg) {
    var o = toObj(this, "find");
    var len = toLen(o.length);
    requireFn(fn, "find");
    for (var k = 0; k < len; k++) {
      var v = o[k];
      if (invoke3(fn, thisArg, v, k, o)) return v;
    }
    return undefined;
  });
  def(Array.prototype, "findIndex", function (fn, thisArg) {
    var o = toObj(this, "findIndex");
    var len = toLen(o.length);
    requireFn(fn, "findIndex");
    for (var k = 0; k < len; k++) {
      if (invoke3(fn, thisArg, o[k], k, o)) return k;
    }
    return -1;
  });
  def(Array.prototype, "findLast", function (fn, thisArg) {
    var o = toObj(this, "findLast");
    var len = toLen(o.length);
    requireFn(fn, "findLast");
    for (var k = len - 1; k >= 0; k--) {
      var v = o[k];
      if (invoke3(fn, thisArg, v, k, o)) return v;
    }
    return undefined;
  });
  def(Array.prototype, "findLastIndex", function (fn, thisArg) {
    var o = toObj(this, "findLastIndex");
    var len = toLen(o.length);
    requireFn(fn, "findLastIndex");
    for (var k = len - 1; k >= 0; k--) {
      if (invoke3(fn, thisArg, o[k], k, o)) return k;
    }
    return -1;
  });
  def(Array.prototype, "flatMap", function (fn, thisArg) {
    var o = toObj(this, "flatMap");
    var len = toLen(o.length);
    requireFn(fn, "flatMap");
    var out = [];
    for (var k = 0; k < len; k++) {
      if (k in o) {
        var r = invoke3(fn, thisArg, o[k], k, o);
        if (Array.isArray(r)) {
          for (var j = 0; j < r.length; j++) out.push(r[j]);
        } else {
          out.push(r);
        }
      }
    }
    return out;
  });
  def(Array.prototype, "reduce", function (fn) {
    var o = toObj(this, "reduce");
    var len = toLen(o.length);
    requireFn(fn, "reduce");
    var k = 0, acc;
    if (arguments.length >= 2) {
      acc = arguments[1];
    } else {
      while (k < len && !(k in o)) k++;
      if (k >= len) throw new TypeError("Reduce of empty array with no initial value");
      acc = o[k++];
    }
    for (; k < len; k++) {
      if (k in o) acc = fn(acc, o[k], k, o);
    }
    return acc;
  });
  def(Array.prototype, "reduceRight", function (fn) {
    var o = toObj(this, "reduceRight");
    var len = toLen(o.length);
    requireFn(fn, "reduceRight");
    var k = len - 1, acc;
    if (arguments.length >= 2) {
      acc = arguments[1];
    } else {
      while (k >= 0 && !(k in o)) k--;
      if (k < 0) throw new TypeError("Reduce of empty array with no initial value");
      acc = o[k--];
    }
    for (; k >= 0; k--) {
      if (k in o) acc = fn(acc, o[k], k, o);
    }
    return acc;
  });
  def(Array.prototype, "sort", function (cmp) {
    var o = toObj(this, "sort");
    var len = toLen(o.length);
    return sortItems(o, len, cmp, false);
  });
  if (typeof Array.prototype.toSorted === "function") {
    def(Array.prototype, "toSorted", function (cmp) {
      var o = toObj(this, "toSorted");
      var len = toLen(o.length);
      return sortItems(o, len, cmp, true);
    });
  }
  if (typeof _origFrom === "function") {
    def(Array, "from", function (items, mapFn, thisArg) {
      if (mapFn !== undefined) requireFn(mapFn, "Array.from");
      var arr = _origFrom(items);
      if (mapFn === undefined) return arr;
      return arr.map(mapFn, thisArg);
    });
  }
})();
"#;
