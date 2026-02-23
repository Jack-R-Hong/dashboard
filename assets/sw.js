self.addEventListener("push", (event) => {
  if (!event.data) return;

  let payload;
  try {
    payload = event.data.json();
  } catch {
    payload = { title: "Notification", body: event.data.text() };
  }

  const options = {
    body: "New encrypted message received",
    icon: payload.icon || "/favicon.ico",
    tag: "zclaw-push",
    requireInteraction: true,
    data: {
      e2eCiphertext: payload.body,
      originalPayload: payload,
    },
  };

  event.waitUntil(
    Promise.all([
      self.registration.showNotification("ZeroClaw Dashboard", options),
      self.clients.matchAll({ type: "window" }).then((clients) => {
        clients.forEach((client) => {
          client.postMessage({
            type: "PUSH_RECEIVED",
            e2eCiphertext: payload.body,
            metadata: { tag: payload.tag, icon: payload.icon },
          });
        });
      }),
    ])
  );
});

self.addEventListener("notificationclick", (event) => {
  event.notification.close();
  event.waitUntil(
    self.clients.matchAll({ type: "window" }).then((clients) => {
      if (clients.length > 0) {
        return clients[0].focus();
      }
      return self.clients.openWindow("/");
    })
  );
});
