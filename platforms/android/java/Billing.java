package @PACKAGE@;

import android.app.Activity;

import com.android.billingclient.api.AcknowledgePurchaseParams;
import com.android.billingclient.api.BillingClient;
import com.android.billingclient.api.BillingClientStateListener;
import com.android.billingclient.api.BillingFlowParams;
import com.android.billingclient.api.BillingResult;
import com.android.billingclient.api.PendingPurchasesParams;
import com.android.billingclient.api.ProductDetails;
import com.android.billingclient.api.Purchase;
import com.android.billingclient.api.PurchasesUpdatedListener;
import com.android.billingclient.api.QueryProductDetailsParams;
import com.android.billingclient.api.QueryPurchasesParams;

import java.util.Collections;
import java.util.List;

/**
 * Google Play Billing for the one-time "full game" unlock (Chapters 2-4).
 *
 * The Rust side only calls two static methods through JNI:
 *   poll(activity)   -> "state|owned|known|pending|price|message"  (starts the connection on first call)
 *   command(name)    -> "buy" or "restore"
 * Everything else happens on the UI thread with the Play Billing callbacks.
 */
public final class Billing implements PurchasesUpdatedListener, BillingClientStateListener {
    /** The in-app product ID created in Play Console (Monetize -> Products -> In-app products). */
    public static final String PRODUCT = "full_game";

    private static Billing inst;
    /** 0 connecting, 1 ready, 2 unavailable (no Play Store / not signed in / not from Play) */
    private static volatile int state = 0;
    private static volatile boolean owned = false;
    /** true once Play has answered "what does this user own?" at least once */
    private static volatile boolean known = false;
    private static volatile boolean pending = false;
    private static volatile String price = "";
    private static volatile String message = "";

    private final Activity act;
    private BillingClient client;
    private ProductDetails details;

    private Billing(Activity a) {
        act = a;
    }

    public static synchronized String poll(Activity a) {
        if (inst == null && a != null) {
            inst = new Billing(a);
            a.runOnUiThread(inst::connect);
        }
        String m = message;
        message = "";
        return state + "|" + (owned ? 1 : 0) + "|" + (known ? 1 : 0) + "|" + (pending ? 1 : 0) + "|"
                + price.replace('|', '/') + "|" + m.replace('|', '/');
    }

    public static void command(String what) {
        final Billing b = inst;
        if (b == null) return;
        b.act.runOnUiThread(() -> {
            if ("buy".equals(what)) b.buy();
            else b.refresh();
        });
    }

    private void connect() {
        try {
            client = BillingClient.newBuilder(act)
                    .setListener(this)
                    .enablePendingPurchases(PendingPurchasesParams.newBuilder().enableOneTimeProducts().build())
                    .enableAutoServiceReconnection()
                    .build();
            client.startConnection(this);
        } catch (Throwable t) {
            state = 2;
        }
    }

    @Override
    public void onBillingSetupFinished(BillingResult r) {
        if (r.getResponseCode() == BillingClient.BillingResponseCode.OK) {
            state = 1;
            refresh();
        } else {
            state = 2;
        }
    }

    @Override
    public void onBillingServiceDisconnected() {
        // auto reconnection is enabled; the next call reconnects
    }

    /** Ask Play what the user owns and what the unlock costs. */
    private void refresh() {
        if (client == null) return;
        if (!client.isReady()) {
            client.startConnection(this);
            return;
        }
        client.queryPurchasesAsync(
                QueryPurchasesParams.newBuilder().setProductType(BillingClient.ProductType.INAPP).build(),
                (r, list) -> {
                    if (r.getResponseCode() == BillingClient.BillingResponseCode.OK) {
                        handle(list, true);
                        known = true;
                    }
                });
        QueryProductDetailsParams.Product p = QueryProductDetailsParams.Product.newBuilder()
                .setProductId(PRODUCT).setProductType(BillingClient.ProductType.INAPP).build();
        client.queryProductDetailsAsync(
                QueryProductDetailsParams.newBuilder().setProductList(Collections.singletonList(p)).build(),
                (r, result) -> {
                    if (r.getResponseCode() != BillingClient.BillingResponseCode.OK || result == null) return;
                    for (ProductDetails d : result.getProductDetailsList()) {
                        if (PRODUCT.equals(d.getProductId())) {
                            details = d;
                            ProductDetails.OneTimePurchaseOfferDetails o = d.getOneTimePurchaseOfferDetails();
                            // "€4,99~EUR": the game shows the currency code if its font lacks the symbol
                            if (o != null) price = o.getFormattedPrice() + "~" + o.getPriceCurrencyCode();
                        }
                    }
                });
    }

    private void buy() {
        if (client == null || !client.isReady()) {
            message = "Google Play is not available right now.";
            refresh();
            return;
        }
        if (details == null) {
            message = "The store isn't ready yet. Please try again in a moment.";
            refresh();
            return;
        }
        BillingFlowParams.ProductDetailsParams pp = BillingFlowParams.ProductDetailsParams.newBuilder()
                .setProductDetails(details).build();
        BillingResult r = client.launchBillingFlow(act,
                BillingFlowParams.newBuilder().setProductDetailsParamsList(Collections.singletonList(pp)).build());
        if (r.getResponseCode() == BillingClient.BillingResponseCode.ITEM_ALREADY_OWNED) {
            refresh();
        } else if (r.getResponseCode() != BillingClient.BillingResponseCode.OK) {
            message = "The purchase could not be started (" + r.getResponseCode() + ").";
        }
    }

    @Override
    public void onPurchasesUpdated(BillingResult r, List<Purchase> list) {
        int code = r.getResponseCode();
        if (code == BillingClient.BillingResponseCode.OK && list != null) {
            handle(list, false);
        } else if (code == BillingClient.BillingResponseCode.USER_CANCELED) {
            message = "Purchase cancelled.";
        } else if (code == BillingClient.BillingResponseCode.ITEM_ALREADY_OWNED) {
            refresh();
        } else {
            message = "The purchase didn't go through (" + code + ").";
        }
    }

    /** @param complete the list is everything the user owns (so a missing unlock means not owned) */
    private void handle(List<Purchase> list, boolean complete) {
        boolean own = false, pend = false;
        for (Purchase p : list) {
            if (!p.getProducts().contains(PRODUCT)) continue;
            if (p.getPurchaseState() == Purchase.PurchaseState.PURCHASED) {
                own = true;
                if (!p.isAcknowledged()) acknowledge(p);
            } else if (p.getPurchaseState() == Purchase.PurchaseState.PENDING) {
                pend = true;
            }
        }
        if (own || complete) owned = own;
        pending = pend && !own;
    }

    /** Purchases must be acknowledged within 3 days or Google refunds them. */
    private void acknowledge(Purchase p) {
        client.acknowledgePurchase(
                AcknowledgePurchaseParams.newBuilder().setPurchaseToken(p.getPurchaseToken()).build(),
                r -> { });
    }
}
