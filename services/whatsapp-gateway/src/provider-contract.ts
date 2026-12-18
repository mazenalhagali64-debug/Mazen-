/**
 * Transport-neutral contract for the isolated WhatsApp gateway.
 * Implement only after a provider is explicitly selected and reviewed.
 * Never return raw session material or OTP values from this interface.
 */
export type GatewayState = 'disconnected' | 'connecting' | 'qr_pending' | 'connected' | 'logged_out' | 'error'

export interface PairingChallenge {
  /** Short-lived QR payload. Admin-only; never persist or log it. */
  qrPayload: string
  expiresAt: string
}

export interface GatewayStatus {
  state: GatewayState
  connectedAt?: string
  lastErrorCode?: string
}

export interface WhatsAppProvider {
  status(): Promise<GatewayStatus>
  startPairing(): Promise<PairingChallenge>
  logoutAndClearSession(): Promise<void>
  sendVerificationMessage(input: {
    phoneE164: string
    code: string
    requestId: string
  }): Promise<{ providerMessageId: string }>
}
