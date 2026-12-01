/*!
 * BlockFinaX widget loader. Puts BlockFinaX perps inside your page, with your branding.
 *
 *   <div id="trade"></div>
 *   <script src="https://testnet.blockfinax.com/widget.js"></script>
 *   <script>
 *     const widget = BlockFinaX.mount({
 *       element: "#trade",
 *       key: "bfx_pk_test_...",              // your widget key (Partner dashboard > Keys)
 *       account: "G...",                     // the trader's Stellar address in your wallet
 *       // Called when the trader allows USDC, deposits, withdraws or enables trading.
 *       // Sign the transaction with the trader's wallet and return the signed XDR.
 *       signTransaction: async (xdr, { networkPassphrase, label }) => signedXdr,
 *       market: 1,                           // optional: 1 USDC/NGN, 2 USDC/GHS, 3 USDC/KES, 4 USDC/ZAR
 *       height: "900px",                     // optional: the frame's height (default 900px; it scrolls inside)
 *     });
 *     widget.setAccount("G...");             // when the trader switches account
 *     widget.destroy();                      // to remove it
 *   </script>
 *
 * The widget runs in a frame on BlockFinaX's site. It never sees your wallet keys: it asks this
 * page to sign, and this page only answers the BlockFinaX frame it created.
 */
(function () {
  "use strict";
  var script = document.currentScript;
  var BASE = script && script.src ? new URL(script.src).origin : "https://blockfinax.com";

  function mount(opts) {
    opts = opts || {};
    var el = typeof opts.element === "string" ? document.querySelector(opts.element) : opts.element;
    if (!el) throw new Error("BlockFinaX: element not found");
    if (!opts.key || !/^bfx_pk_(test|live)_/.test(opts.key)) throw new Error("BlockFinaX: a widget key (bfx_pk_...) is required");
    if (typeof opts.signTransaction !== "function") throw new Error("BlockFinaX: signTransaction(xdr, info) is required");

    var account = opts.account || null;
    var frame = document.createElement("iframe");
    var q = "key=" + encodeURIComponent(opts.key) + "&parent=" + encodeURIComponent(window.location.origin) + (opts.market ? "&market=" + encodeURIComponent(opts.market) : "");
    frame.src = BASE + "/embed/perps?" + q;
    frame.title = "Trading";
    frame.style.cssText = "width:100%;border:0;display:block;min-height:480px;height:" + (opts.height || "900px") + ";color-scheme:normal;";
    frame.setAttribute("allow", "clipboard-write");
    el.appendChild(frame);

    function send(msg) {
      if (frame.contentWindow) { msg.source = "bfx-host"; frame.contentWindow.postMessage(msg, BASE); }
    }

    function onMessage(ev) {
      // Only the frame this page created, from BlockFinaX's origin.
      if (ev.origin !== BASE || ev.source !== frame.contentWindow) return;
      var d = ev.data || {};
      if (d.source !== "bfx-widget") return;
      if (d.type === "ready") send({ type: "account", account: account });
      if (d.type === "resize" && opts.height === "auto" && typeof d.height === "number") {
        frame.style.height = Math.max(420, Math.min(4000, d.height)) + "px";
      }
      if (d.type === "sign" && typeof d.xdr === "string") {
        Promise.resolve()
          .then(function () { return opts.signTransaction(d.xdr, { networkPassphrase: d.networkPassphrase, label: d.label }); })
          .then(function (signed) {
            if (typeof signed !== "string" || !signed) throw new Error("The wallet returned no signed transaction");
            send({ type: "signed", id: d.id, xdr: signed });
          })
          .catch(function (e) { send({ type: "sign-error", id: d.id, message: (e && e.message) || "The wallet did not sign" }); });
      }
    }
    window.addEventListener("message", onMessage);

    return {
      setAccount: function (a) { account = a || null; send({ type: "account", account: account }); },
      destroy: function () { window.removeEventListener("message", onMessage); frame.remove(); },
      frame: frame,
    };
  }

  window.BlockFinaX = { mount: mount, version: "1" };
})();
