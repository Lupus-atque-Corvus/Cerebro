package de.cerebro.app;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.SharedPreferences;
import android.os.Bundle;
import android.text.InputType;
import android.view.Menu;
import android.view.MenuItem;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.EditText;
import android.widget.Toast;

/**
 * Zeigt die Web-Oberfläche des Hosts (H6). Die Adresse wird beim ersten Start
 * abgefragt und gespeichert; das Token gibt man in der Seite selbst ein.
 */
public class MainActivity extends Activity {
    private static final String PREFS = "cerebro";
    private static final String KEY_HOST = "host";
    private static final int MENU_HOST = 1;
    private static final int MENU_RELOAD = 2;

    private WebView web;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        web = new WebView(this);
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        // Die Seite hält das Token im sessionStorage.
        settings.setDomStorageEnabled(true);
        web.setWebViewClient(new WebViewClient() {
            @Override
            public void onReceivedError(WebView view, WebResourceRequest request, WebResourceError error) {
                if (request.isForMainFrame()) {
                    Toast.makeText(MainActivity.this, R.string.error_page, Toast.LENGTH_LONG).show();
                }
            }
        });
        setContentView(web);
        if (state != null) {
            web.restoreState(state);
        } else if (host().isEmpty()) {
            askHost();
        } else {
            web.loadUrl(host());
        }
    }

    private String host() {
        return getSharedPreferences(PREFS, MODE_PRIVATE).getString(KEY_HOST, "");
    }

    private void askHost() {
        EditText input = new EditText(this);
        input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        input.setHint(R.string.host_hint);
        input.setText(host());
        new AlertDialog.Builder(this)
                .setTitle(R.string.host_title)
                .setView(input)
                .setPositiveButton(R.string.save, (d, w) -> {
                    String url = input.getText().toString().trim();
                    if (!url.startsWith("http://") && !url.startsWith("https://")) {
                        url = "http://" + url;
                    }
                    SharedPreferences.Editor e = getSharedPreferences(PREFS, MODE_PRIVATE).edit();
                    e.putString(KEY_HOST, url).apply();
                    web.loadUrl(url);
                })
                .show();
    }

    @Override
    public boolean onCreateOptionsMenu(Menu menu) {
        menu.add(0, MENU_RELOAD, 0, R.string.reload);
        menu.add(0, MENU_HOST, 1, R.string.host_menu);
        return true;
    }

    @Override
    public boolean onOptionsItemSelected(MenuItem item) {
        if (item.getItemId() == MENU_HOST) {
            askHost();
            return true;
        }
        if (item.getItemId() == MENU_RELOAD) {
            web.reload();
            return true;
        }
        return super.onOptionsItemSelected(item);
    }

    @Override
    protected void onSaveInstanceState(Bundle out) {
        super.onSaveInstanceState(out);
        web.saveState(out);
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        if (web.canGoBack()) {
            web.goBack();
        } else {
            super.onBackPressed();
        }
    }
}
