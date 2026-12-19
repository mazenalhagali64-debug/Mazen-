export function createFakeWhatsAppProvider(sent = []) {
  return {
    async status() {
      return { state: 'connected', connectedAt: new Date(0).toISOString() }
    },
    async startPairing() {
      return { qrPayload: 'FAKE-QR-ONLY-NOT-A-REAL-SESSION', expiresAt: new Date(60_000).toISOString() }
    },
    async logoutAndClearSession() {},
    async sendVerificationMessage(input) {
      sent.push(input)
      return { providerMessageId: 'fake-provider-message' }
    }
  }
}
