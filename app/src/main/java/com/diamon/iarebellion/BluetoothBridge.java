package com.diamon.iarebellion;

import android.Manifest;
import android.annotation.SuppressLint;
import android.app.Activity;
import android.bluetooth.BluetoothAdapter;
import android.bluetooth.BluetoothClass;
import android.bluetooth.BluetoothDevice;
import android.bluetooth.BluetoothManager;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageManager;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;

/**
 * Puente Java mínimo para el cooperativo Bluetooth clásico.
 *
 * Android no permite implementar BroadcastReceiver directamente desde Rust o
 * C++, así que esta clase recibe los resultados de la búsqueda, solicita la
 * visibilidad del teléfono y lanza el diálogo de vinculación del sistema
 * (código y sincronización) en cuanto aparece un dispositivo cercano.
 */
@SuppressLint("MissingPermission")
public final class BluetoothBridge {
    private static final String TAG = "AIRebellionBT";
    private static final int REQUEST_DISCOVERABLE = 96;
    private static final int DISCOVERABLE_SECONDS = 300;
    private static final long PUMP_MS = 1500L;
    private static final long DISCOVERY_COOLDOWN_MS = 3000L;
    private static final long BONDED_COOLDOWN_MS = 4000L;

    private final Object lock = new Object();
    private final Handler main = new Handler(Looper.getMainLooper());
    private final Map<String, BluetoothDevice> discovered =
            new LinkedHashMap<String, BluetoothDevice>();
    private final Map<String, Boolean> bondRequested = new LinkedHashMap<String, Boolean>();

    private Activity activity;
    private Context appContext;
    private BluetoothManager manager;
    private List<BluetoothDevice> snapshot = new ArrayList<BluetoothDevice>();
    private boolean receiverRegistered;
    private boolean active;
    private boolean visibilityRequested;
    private String bondingAddress;

    private final Runnable pump = new Runnable() {
        @Override
        public void run() {
            boolean running;
            synchronized (lock) {
                running = active;
            }
            if (!running) {
                return;
            }
            ensureReceiver();
            BluetoothAdapter adapter = getAdapter();
            if (adapter == null) {
                return;
            }
            boolean enabled;
            try {
                enabled = adapter.isEnabled();
            } catch (Throwable error) {
                log("No se pudo consultar el adaptador: " + error);
                return;
            }
            if (!enabled) {
                schedulePump(PUMP_MS);
                return;
            }
            boolean visibilityLaunched = maybeRequestVisibility(adapter);
            boolean bonding;
            String currentBonding;
            BluetoothDevice bondingDevice;
            synchronized (lock) {
                currentBonding = bondingAddress;
                bondingDevice = currentBonding != null ? discovered.get(currentBonding) : null;
            }
            if (currentBonding != null && bondingDevice != null) {
                try {
                    int state = bondingDevice.getBondState();
                    if (state != BluetoothDevice.BOND_BONDING) {
                        synchronized (lock) {
                            if (currentBonding.equals(bondingAddress)) {
                                bondingAddress = null;
                                currentBonding = null;
                            }
                        }
                    }
                } catch (Throwable error) {
                    log("No se pudo verificar la vinculación activa: " + error);
                }
            }
            bonding = currentBonding != null;
            if (!bonding && !visibilityLaunched && hasWindowFocus()) {
                startDiscovery(adapter);
            }
            long next = bonding ? 1000L : (visibilityLaunched || !hasWindowFocus() ? 700L : PUMP_MS);
            schedulePump(next);
        }
    };

    private final BroadcastReceiver receiver = new BroadcastReceiver() {
        @Override
        public void onReceive(Context context, Intent intent) {
            try {
                if (intent == null || intent.getAction() == null) {
                    return;
                }
                String action = intent.getAction();
                if (BluetoothDevice.ACTION_FOUND.equals(action)) {
                    BluetoothDevice device = deviceExtra(intent);
                    if (device != null) {
                        onDeviceFound(device);
                    }
                } else if (BluetoothDevice.ACTION_BOND_STATE_CHANGED.equals(action)) {
                    BluetoothDevice device = deviceExtra(intent);
                    if (device != null) {
                        onBondChanged(device);
                    }
                } else if (BluetoothAdapter.ACTION_DISCOVERY_FINISHED.equals(action)) {
                    boolean running;
                    boolean bonding;
                    synchronized (lock) {
                        running = active;
                        bonding = bondingAddress != null;
                    }
                    if (running && !bonding) {
                        schedulePump(DISCOVERY_COOLDOWN_MS);
                    }
                } else if (BluetoothAdapter.ACTION_STATE_CHANGED.equals(action)) {
                    int state =
                            intent.getIntExtra(BluetoothAdapter.EXTRA_STATE, BluetoothAdapter.ERROR);
                    synchronized (lock) {
                        if (state == BluetoothAdapter.STATE_OFF) {
                            visibilityRequested = false;
                        }
                    }
                    if (state == BluetoothAdapter.STATE_ON) {
                        schedulePump(500L);
                    }
                }
            } catch (Throwable error) {
                log("Error al recibir broadcast Bluetooth: " + error);
            }
        }
    };

    public BluetoothBridge() {
    }

    /** Se invoca desde Rust en el hilo principal de NativeActivity. */
    public void init(Activity target) {
        Activity previous;
        synchronized (lock) {
            previous = activity;
            activity = target;
            if (previous != target) {
                visibilityRequested = false;
            }
        }
        if (target == null) {
            return;
        }
        manager = (BluetoothManager) target.getSystemService(Context.BLUETOOTH_SERVICE);
        appContext = target.getApplicationContext();
        ensureReceiver();
    }

    public void close() {
        stopSession();
        final Context context;
        synchronized (lock) {
            context = appContext;
            activity = null;
            snapshot = new ArrayList<BluetoothDevice>();
        }
        if (context != null) {
            main.post(new Runnable() {
                @Override
                public void run() {
                    synchronized (lock) {
                        if (receiverRegistered && context != null) {
                            receiverRegistered = false;
                            try {
                                context.unregisterReceiver(receiver);
                            } catch (Throwable error) {
                                log("No se pudo cerrar el receptor: " + error);
                            }
                        }
                    }
                }
            });
        }
    }

    private BluetoothAdapter getAdapter() {
        BluetoothManager current = manager;
        if (current == null) {
            Activity target;
            synchronized (lock) {
                target = activity;
            }
            if (target != null) {
                try {
                    current = (BluetoothManager) target.getSystemService(Context.BLUETOOTH_SERVICE);
                    manager = current;
                } catch (Throwable error) {
                    log("No se pudo obtener BluetoothManager: " + error);
                }
            }
        }
        try {
            if (current != null) {
                BluetoothAdapter adapter = current.getAdapter();
                if (adapter != null) {
                    return adapter;
                }
            }
        } catch (Throwable error) {
            log("No se pudo obtener el adaptador: " + error);
        }
        try {
            return BluetoothAdapter.getDefaultAdapter();
        } catch (Throwable error) {
            log("No se pudo obtener el adaptador predeterminado: " + error);
            return null;
        }
    }

    private void ensureReceiver() {
        final Context context;
        final boolean needed;
        synchronized (lock) {
            context = appContext;
            needed = !receiverRegistered && context != null;
        }
        if (!needed) {
            return;
        }
        IntentFilter filter = new IntentFilter();
        filter.addAction(BluetoothDevice.ACTION_FOUND);
        filter.addAction(BluetoothDevice.ACTION_BOND_STATE_CHANGED);
        filter.addAction(BluetoothAdapter.ACTION_DISCOVERY_FINISHED);
        filter.addAction(BluetoothAdapter.ACTION_STATE_CHANGED);
        try {
            if (Build.VERSION.SDK_INT >= 33) {
                context.registerReceiver(receiver, filter, Context.RECEIVER_EXPORTED);
            } else {
                context.registerReceiver(receiver, filter);
            }
            synchronized (lock) {
                receiverRegistered = true;
            }
            log("Receptor de búsqueda Bluetooth registrado");
        } catch (Throwable error) {
            log("No se pudo registrar el receptor Bluetooth: " + error);
        }
    }

    private void schedulePump(long delayMs) {
        main.removeCallbacks(pump);
        main.postDelayed(pump, delayMs);
    }

    public void startSession(boolean host) {
        synchronized (lock) {
            active = true;
            discovered.clear();
            bondRequested.clear();
            bondingAddress = null;
            visibilityRequested = false;
        }
        log("Sesión Bluetooth iniciada (" + (host ? "anfitrión" : "invitado") + ")");
        schedulePump(0L);
    }

    public void stopSession() {
        synchronized (lock) {
            active = false;
            bondingAddress = null;
            discovered.clear();
        }
        main.removeCallbacks(pump);
        final BluetoothAdapter adapter = getAdapter();
        main.post(new Runnable() {
            @Override
            public void run() {
                cancelDiscovery(adapter);
            }
        });
    }

    private boolean hasWindowFocus() {
        final Activity target;
        synchronized (lock) {
            target = activity;
        }
        if (target == null) {
            return false;
        }
        try {
            return target.hasWindowFocus();
        } catch (Throwable error) {
            log("No se pudo consultar el foco de la ventana: " + error);
            return true;
        }
    }

    private void cancelDiscovery(BluetoothAdapter adapter) {
        if (adapter == null) {
            return;
        }
        try {
            if (canScan() && adapter.isDiscovering()) {
                adapter.cancelDiscovery();
            }
        } catch (Throwable error) {
            log("No se pudo cancelar la búsqueda: " + error);
        }
    }

    /** Devuelve la lista estable de dispositivos (vinculados y descubiertos). */
    public int refreshDevices() {
        List<BluetoothDevice> devices = deviceList();
        synchronized (lock) {
            snapshot = devices;
        }
        return devices.size();
    }

    public BluetoothDevice deviceAt(int index) {
        synchronized (lock) {
            if (index < 0 || index >= snapshot.size()) {
                return null;
            }
            return snapshot.get(index);
        }
    }

    public boolean isBonded(BluetoothDevice device) {
        if (device == null) {
            return false;
        }
        try {
            return device.getBondState() == BluetoothDevice.BOND_BONDED;
        } catch (Throwable error) {
            log("No se pudo consultar el estado de vinculación: " + error);
            return false;
        }
    }

    private static boolean isCandidatePeer(BluetoothDevice device) {
        try {
            BluetoothClass btClass = device.getBluetoothClass();
            if (btClass == null) {
                return true;
            }
            int major = btClass.getMajorDeviceClass();
            if (major == BluetoothClass.Device.Major.WEARABLE
                    || major == BluetoothClass.Device.Major.PERIPHERAL
                    || major == BluetoothClass.Device.Major.IMAGING
                    || major == BluetoothClass.Device.Major.HEALTH
                    || major == BluetoothClass.Device.Major.TOY) {
                return false;
            }
            int devClass = btClass.getDeviceClass();
            switch (devClass) {
                case BluetoothClass.Device.AUDIO_VIDEO_WEARABLE_HEADSET:
                case BluetoothClass.Device.AUDIO_VIDEO_HANDSFREE:
                case BluetoothClass.Device.AUDIO_VIDEO_HEADPHONES:
                case BluetoothClass.Device.AUDIO_VIDEO_PORTABLE_AUDIO:
                case BluetoothClass.Device.AUDIO_VIDEO_CAR_AUDIO:
                case BluetoothClass.Device.AUDIO_VIDEO_LOUDSPEAKER:
                case BluetoothClass.Device.AUDIO_VIDEO_HIFI_AUDIO:
                case BluetoothClass.Device.AUDIO_VIDEO_MICROPHONE:
                    return false;
                default:
                    return true;
            }
        } catch (Throwable error) {
            return true;
        }
    }

    private static boolean isPhoneDevice(BluetoothDevice device) {
        try {
            BluetoothClass btClass = device.getBluetoothClass();
            return btClass != null
                    && btClass.getMajorDeviceClass() == BluetoothClass.Device.Major.PHONE;
        } catch (Throwable error) {
            return false;
        }
    }

    private List<BluetoothDevice> deviceList() {
        LinkedHashMap<String, BluetoothDevice> all =
                new LinkedHashMap<String, BluetoothDevice>();
        BluetoothAdapter adapter = getAdapter();
        if (adapter != null && canConnect()) {
            try {
                Set<BluetoothDevice> bonded = adapter.getBondedDevices();
                if (bonded != null) {
                    for (BluetoothDevice device : bonded) {
                        if (device == null || !isCandidatePeer(device)) {
                            continue;
                        }
                        try {
                            all.put(device.getAddress(), device);
                        } catch (Throwable error) {
                            log("Dispositivo vinculado sin dirección: " + error);
                        }
                    }
                }
            } catch (Throwable error) {
                log("No se pudo leer la lista de vinculados: " + error);
            }
        }
        synchronized (lock) {
            for (Map.Entry<String, BluetoothDevice> entry : discovered.entrySet()) {
                BluetoothDevice device = entry.getValue();
                if (!all.containsKey(entry.getKey()) && device != null && isCandidatePeer(device)) {
                    all.put(entry.getKey(), device);
                }
            }
        }
        List<BluetoothDevice> phones = new ArrayList<BluetoothDevice>();
        List<BluetoothDevice> others = new ArrayList<BluetoothDevice>();
        for (BluetoothDevice device : all.values()) {
            if (isPhoneDevice(device)) {
                phones.add(device);
            } else {
                others.add(device);
            }
        }
        phones.addAll(others);
        return phones;
    }

    private static BluetoothDevice deviceExtra(Intent intent) {
        try {
            if (Build.VERSION.SDK_INT >= 33) {
                return intent.getParcelableExtra(BluetoothDevice.EXTRA_DEVICE, BluetoothDevice.class);
            }
            @SuppressWarnings("deprecation")
            BluetoothDevice device = intent.getParcelableExtra(BluetoothDevice.EXTRA_DEVICE);
            return device;
        } catch (Throwable error) {
            log("No se pudo leer el dispositivo del broadcast: " + error);
            return null;
        }
    }

    private boolean hasPermission(String permission) {
        final Context context;
        synchronized (lock) {
            context = appContext != null ? appContext : activity;
        }
        if (context == null) {
            return false;
        }
        try {
            return context.checkSelfPermission(permission) == PackageManager.PERMISSION_GRANTED;
        } catch (Throwable error) {
            return false;
        }
    }

    private boolean canConnect() {
        return Build.VERSION.SDK_INT < 31
                || hasPermission(Manifest.permission.BLUETOOTH_CONNECT);
    }

    private boolean canScan() {
        if (Build.VERSION.SDK_INT >= 31) {
            return hasPermission(Manifest.permission.BLUETOOTH_SCAN);
        }
        return hasPermission(Manifest.permission.ACCESS_FINE_LOCATION);
    }

    /** Devuelve true si acaba de abrir el diálogo del sistema para ser visible. */
    private boolean maybeRequestVisibility(final BluetoothAdapter adapter) {
        if (adapter == null) {
            return false;
        }
        final Activity target;
        synchronized (lock) {
            if (!active || visibilityRequested) {
                return false;
            }
            target = activity;
        }
        if (target == null) {
            return false;
        }
        if (Build.VERSION.SDK_INT >= 31
                && !hasPermission(Manifest.permission.BLUETOOTH_ADVERTISE)) {
            return false;
        }
        try {
            if (adapter.getScanMode() == BluetoothAdapter.SCAN_MODE_CONNECTABLE_DISCOVERABLE) {
                synchronized (lock) {
                    visibilityRequested = true;
                }
                return false;
            }
        } catch (Throwable error) {
            log("No se pudo consultar la visibilidad Bluetooth: " + error);
        }
        synchronized (lock) {
            if (!active || visibilityRequested) {
                return false;
            }
            visibilityRequested = true;
        }
        try {
            Intent intent = new Intent(BluetoothAdapter.ACTION_REQUEST_DISCOVERABLE);
            intent.putExtra(BluetoothAdapter.EXTRA_DISCOVERABLE_DURATION, DISCOVERABLE_SECONDS);
            target.startActivityForResult(intent, REQUEST_DISCOVERABLE);
            log("Solicitada visibilidad Bluetooth para buscar y vincular");
            return true;
        } catch (Throwable error) {
            synchronized (lock) {
                visibilityRequested = false;
            }
            log("No se pudo solicitar visibilidad Bluetooth: " + error);
            return false;
        }
    }

    private void startDiscovery(BluetoothAdapter adapter) {
        boolean running;
        synchronized (lock) {
            running = active;
        }
        if (!running || adapter == null) {
            return;
        }
        if (!canScan()) {
            return;
        }
        try {
            if (!adapter.isEnabled()) {
                return;
            }
            if (adapter.isDiscovering()) {
                return;
            }
            if (!adapter.startDiscovery()) {
                log("El sistema no inició la búsqueda Bluetooth");
            }
        } catch (Throwable error) {
            log("No se pudo iniciar la búsqueda Bluetooth: " + error);
        }
    }

    private void onDeviceFound(BluetoothDevice device) {
        final String address;
        final int state;
        try {
            address = device.getAddress();
            state = device.getBondState();
        } catch (Throwable error) {
            log("No se pudo leer el dispositivo encontrado: " + error);
            return;
        }
        if (!isCandidatePeer(device)) {
            return;
        }
        synchronized (lock) {
            if (!active) {
                return;
            }
            discovered.put(address, device);
        }
        log("Dispositivo encontrado: " + address + " estado " + state);
        if (state == BluetoothDevice.BOND_NONE) {
            requestBond(device, address);
        }
    }

    private void requestBond(final BluetoothDevice device, final String address) {
        int state;
        try {
            state = device.getBondState();
        } catch (Throwable error) {
            log("No se pudo leer el estado antes de vincular: " + error);
            return;
        }
        if (state != BluetoothDevice.BOND_NONE) {
            return;
        }
        synchronized (lock) {
            if (!active || bondingAddress != null || bondRequested.containsKey(address)) {
                return;
            }
            bondingAddress = address;
            bondRequested.put(address, Boolean.TRUE);
        }
        main.removeCallbacks(pump);
        cancelDiscovery(getAdapter());
        boolean started = false;
        try {
            started = device.createBond();
        } catch (Throwable error) {
            log("No se pudo lanzar la vinculación de " + address + ": " + error);
        }
        if (!started) {
            log("El sistema rechazó la vinculación de " + address);
            synchronized (lock) {
                if (address.equals(bondingAddress)) {
                    bondingAddress = null;
                }
            }
            schedulePump(700L);
        } else {
            log("Diálogo de vinculación solicitado para " + address);
            schedulePump(1500L);
        }
    }

    private void onBondChanged(BluetoothDevice device) {
        try {
            String address = device.getAddress();
            int state = device.getBondState();
            synchronized (lock) {
                if (!active) {
                    return;
                }
                discovered.put(address, device);
                if (state == BluetoothDevice.BOND_BONDED || state == BluetoothDevice.BOND_NONE) {
                    if (address.equals(bondingAddress)) {
                        bondingAddress = null;
                    }
                }
            }
            if (state == BluetoothDevice.BOND_BONDED) {
                log("Vinculación completada: " + address);
                // Deja tiempo a que el invitado abra RFCOMM antes de reanudar la búsqueda.
                schedulePump(BONDED_COOLDOWN_MS);
            } else if (state == BluetoothDevice.BOND_NONE) {
                log("Vinculación cancelada o fallida: " + address);
                schedulePump(900L);
            }
        } catch (Throwable error) {
            log("No se pudo procesar el cambio de vinculación: " + error);
        }
    }

    private static void log(String message) {
        try {
            Log.e(TAG, message);
        } catch (Throwable ignored) {
        }
    }
}
