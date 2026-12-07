#[doc = "Register `MODE_SETTINGS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODE_SETTINGS` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 1 - Bus monitoring mode. In this mode CTU CAN FD only receives frames and sends only recessive bits on CAN bus. When a dominant bit is sent, it is re-routed internally so that bus value is not changed. When this mode is enabled, CTU CAN FD will not transmit any frame from TXT Buffers, 0b0 - BMM_DISABLED - Bus monitoring mode disabled. 0b1 - BMM_ENABLED - Bus monitoring mode enabled."]
    #[inline(always)]
    pub fn bmm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Self Test Mode. In this mode transmitted frame is considered valid even if dominant acknowledge was not received. 0b0 - STM_DISABLED - Self test mode disabled. 0b1 - STM_ENABLED - Self test mode enabled."]
    #[inline(always)]
    pub fn stm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Acceptance Filters Mode. If enabled, only RX frames which pass Frame filters are stored in RX buffer. If disabled, every received frame is stored to RX buffer. This bit has meaning only if there is at least one filter available. Otherwise, this bit is reserved. 0b0 - AFM_DISABLED - Acceptance filter mode disabled 0b1 - AFM_ENABLED - Acceptance filter mode enabled"]
    #[inline(always)]
    pub fn afm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Flexible data rate enable. When flexible data rate is enabled CTU CAN FD recognizes CAN FD frames (FDF bit = 1). 0b0 - FDE_DISABLE - Flexible data-rate support disabled. 0b1 - FDE_ENABLE - Flexible data-rate support enabled."]
    #[inline(always)]
    pub fn fde(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Time triggered transmission mode. 0b0 - TTTM_DISABLED - 0b1 - TTTM_ENABLED -"]
    #[inline(always)]
    pub fn tttm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Restricted operation mode. 0b0 - ROM_DISABLED - Restricted operation mode is disabled. 0b1 - ROM_ENABLED - Restricted operation mode is enabled."]
    #[inline(always)]
    pub fn rom(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Acknowledge Forbidden Mode. When enabled, acknowledge is not sent even if received CRC matches the calculated one. 0b0 - ACF_DISABLED - Acknowledge forbidden mode disabled. 0b1 - ACF_ENABLED - Acknowledge forbidden mode enabled."]
    #[inline(always)]
    pub fn acf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Test Mode. In test mode several registers have special features. Reffer to description of Test mode for further Details."]
    #[inline(always)]
    pub fn tstm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - RX Buffer automatic mode. 0b0 - RXBAM_DISABLED - 0b1 - RXBAM_ENABLED -"]
    #[inline(always)]
    pub fn rxbam(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - TXT Buffer Backup mode\\\\ 0b0 - TXBBM_DISABLED - TXT Buffer Backup mode disabled\\\\ 0b1 - TXBBM_ENABLED - TXT Buffer Backup mode enabled\\\\"]
    #[inline(always)]
    pub fn txbbm(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Self-acknowledge mode.\\\\ 0b0 - SAM_DISABLE - Do not send dominant ACK bit when CTU CAN FD sends Acknowledge bit.\\\\ 0b1 - SAM_ENABLE - Send dominant ACK bit when CTU CAN FD transmits CAN frame.\\\\"]
    #[inline(always)]
    pub fn sam(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 16 - Retransmitt Limit Enable. If enabled, CTU CAN FD only attempts to retransmitt each frame up to RTR_TH times. 0b0 - RTRLE_DISABLED - Retransmitt limit is disabled. 0b1 - RTRLE_ENABLED - Retransmitt limit is enabled."]
    #[inline(always)]
    pub fn rtrle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:20 - Retransmitt Limit Threshold. Maximal amount of retransmission attempts when SETTINGS\\[RTRLE\\] is en- Abled."]
    #[inline(always)]
    pub fn rtrth(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x0f) as u8)
    }
    #[doc = "Bit 21 - Internal Loop Back mode. When enabled, CTU CAN FD receives any frame it transmitts. 0b0 - INT_LOOP_DISABLED - Internal loop-back is disabled. 0b1 - INT_LOOP_ENABLED - Internal loop-back is enabled."]
    #[inline(always)]
    pub fn ilbp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Main enable bit of CTU CAN FD. When enabled, CTU CAN FD communicates on CAN bus. When disabled, it is bus-off and does not take part of CAN bus communication. 0b0 - CTU_CAN_DISABLED - The CAN Core is disabled. 0b1 - CTU_CAN_ENABLED - The CAN Core is enabled."]
    #[inline(always)]
    pub fn ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Non ISO FD. When this bit is set, CTU CAN FD is compliant to NON-ISO CAN FD specification (no stuff count field). This bit should be modified only when SETTINGS\\[ENA\\]=0. 0b0 - ISO_FD - The CAN Controller conforms to ISO CAN FD specification. 0b1 - NON_ISO_FD - The CAN Controller conforms to NON ISO CAN FD specification. CANFD 1.0"]
    #[inline(always)]
    pub fn nisofd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Protocol exception handling. When this bit is set, CTU CAN FD will start integration upon detection of protocol exception. This should be modified only when SETTINGS\\[ENA\\] = ’0’. 0b0 - PROTOCOL_EXCEPTION_DISABLED - Protocol exception handling is disabled. 0b1 - PROTOCOL_EXCEPTION_ENABLED - Protocol exception handling is enabled."]
    #[inline(always)]
    pub fn pex(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - All TXT buffers shall go to \"TX failed\" state when CTU CAN FD becomes bus-off. 0b0 - TXTBUF_FAILED_BUS_OFF_DISABLED - TXT Buffers dont go to \"TX failed\" state when CTU CAN FD becomes bus-off. 0b1 - TXTBUF_FAILED_BUS_OFF_ENABLED - TXT Buffers go to \"TX failed\" state when CTU CAN FD becomes bus-off."]
    #[inline(always)]
    pub fn tbfbo(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Frame filters drop Remote frames. 0b0 - DROP_RF_DISABLED - Frame filters accept RTR frames. 0b1 - DROP_RF_ENABLED - Frame filters drop RTR frames."]
    #[inline(always)]
    pub fn fdrf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Enable Parity checks in TXT Buffers and RX Buffer."]
    #[inline(always)]
    pub fn pchke(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Soft reset. Writing logic 1 resets CTU CAN FD. After writing logic 1, logic 0 does not need to be written, this bit is automatically cleared. 0: invalid 1: reset."]
    #[inline(always)]
    pub fn rst(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Bus monitoring mode. In this mode CTU CAN FD only receives frames and sends only recessive bits on CAN bus. When a dominant bit is sent, it is re-routed internally so that bus value is not changed. When this mode is enabled, CTU CAN FD will not transmit any frame from TXT Buffers, 0b0 - BMM_DISABLED - Bus monitoring mode disabled. 0b1 - BMM_ENABLED - Bus monitoring mode enabled."]
    #[inline(always)]
    pub fn bmm(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Self Test Mode. In this mode transmitted frame is considered valid even if dominant acknowledge was not received. 0b0 - STM_DISABLED - Self test mode disabled. 0b1 - STM_ENABLED - Self test mode enabled."]
    #[inline(always)]
    pub fn stm(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Acceptance Filters Mode. If enabled, only RX frames which pass Frame filters are stored in RX buffer. If disabled, every received frame is stored to RX buffer. This bit has meaning only if there is at least one filter available. Otherwise, this bit is reserved. 0b0 - AFM_DISABLED - Acceptance filter mode disabled 0b1 - AFM_ENABLED - Acceptance filter mode enabled"]
    #[inline(always)]
    pub fn afm(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Flexible data rate enable. When flexible data rate is enabled CTU CAN FD recognizes CAN FD frames (FDF bit = 1). 0b0 - FDE_DISABLE - Flexible data-rate support disabled. 0b1 - FDE_ENABLE - Flexible data-rate support enabled."]
    #[inline(always)]
    pub fn fde(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Time triggered transmission mode. 0b0 - TTTM_DISABLED - 0b1 - TTTM_ENABLED -"]
    #[inline(always)]
    pub fn tttm(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Restricted operation mode. 0b0 - ROM_DISABLED - Restricted operation mode is disabled. 0b1 - ROM_ENABLED - Restricted operation mode is enabled."]
    #[inline(always)]
    pub fn rom(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Acknowledge Forbidden Mode. When enabled, acknowledge is not sent even if received CRC matches the calculated one. 0b0 - ACF_DISABLED - Acknowledge forbidden mode disabled. 0b1 - ACF_ENABLED - Acknowledge forbidden mode enabled."]
    #[inline(always)]
    pub fn acf(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Test Mode. In test mode several registers have special features. Reffer to description of Test mode for further Details."]
    #[inline(always)]
    pub fn tstm(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - RX Buffer automatic mode. 0b0 - RXBAM_DISABLED - 0b1 - RXBAM_ENABLED -"]
    #[inline(always)]
    pub fn rxbam(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - TXT Buffer Backup mode\\\\ 0b0 - TXBBM_DISABLED - TXT Buffer Backup mode disabled\\\\ 0b1 - TXBBM_ENABLED - TXT Buffer Backup mode enabled\\\\"]
    #[inline(always)]
    pub fn txbbm(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Self-acknowledge mode.\\\\ 0b0 - SAM_DISABLE - Do not send dominant ACK bit when CTU CAN FD sends Acknowledge bit.\\\\ 0b1 - SAM_ENABLE - Send dominant ACK bit when CTU CAN FD transmits CAN frame.\\\\"]
    #[inline(always)]
    pub fn sam(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 16 - Retransmitt Limit Enable. If enabled, CTU CAN FD only attempts to retransmitt each frame up to RTR_TH times. 0b0 - RTRLE_DISABLED - Retransmitt limit is disabled. 0b1 - RTRLE_ENABLED - Retransmitt limit is enabled."]
    #[inline(always)]
    pub fn rtrle(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:20 - Retransmitt Limit Threshold. Maximal amount of retransmission attempts when SETTINGS\\[RTRLE\\] is en- Abled."]
    #[inline(always)]
    pub fn rtrth(&mut self) -> crate::FieldWriter<'_, MODE_SETTINGS_SPEC, 4> {
        <crate::FieldWriter<'_, MODE_SETTINGS_SPEC, 4>>::new(self, 17)
    }
    #[doc = "Bit 21 - Internal Loop Back mode. When enabled, CTU CAN FD receives any frame it transmitts. 0b0 - INT_LOOP_DISABLED - Internal loop-back is disabled. 0b1 - INT_LOOP_ENABLED - Internal loop-back is enabled."]
    #[inline(always)]
    pub fn ilbp(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Main enable bit of CTU CAN FD. When enabled, CTU CAN FD communicates on CAN bus. When disabled, it is bus-off and does not take part of CAN bus communication. 0b0 - CTU_CAN_DISABLED - The CAN Core is disabled. 0b1 - CTU_CAN_ENABLED - The CAN Core is enabled."]
    #[inline(always)]
    pub fn ena(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Non ISO FD. When this bit is set, CTU CAN FD is compliant to NON-ISO CAN FD specification (no stuff count field). This bit should be modified only when SETTINGS\\[ENA\\]=0. 0b0 - ISO_FD - The CAN Controller conforms to ISO CAN FD specification. 0b1 - NON_ISO_FD - The CAN Controller conforms to NON ISO CAN FD specification. CANFD 1.0"]
    #[inline(always)]
    pub fn nisofd(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Protocol exception handling. When this bit is set, CTU CAN FD will start integration upon detection of protocol exception. This should be modified only when SETTINGS\\[ENA\\] = ’0’. 0b0 - PROTOCOL_EXCEPTION_DISABLED - Protocol exception handling is disabled. 0b1 - PROTOCOL_EXCEPTION_ENABLED - Protocol exception handling is enabled."]
    #[inline(always)]
    pub fn pex(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - All TXT buffers shall go to \"TX failed\" state when CTU CAN FD becomes bus-off. 0b0 - TXTBUF_FAILED_BUS_OFF_DISABLED - TXT Buffers dont go to \"TX failed\" state when CTU CAN FD becomes bus-off. 0b1 - TXTBUF_FAILED_BUS_OFF_ENABLED - TXT Buffers go to \"TX failed\" state when CTU CAN FD becomes bus-off."]
    #[inline(always)]
    pub fn tbfbo(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Frame filters drop Remote frames. 0b0 - DROP_RF_DISABLED - Frame filters accept RTR frames. 0b1 - DROP_RF_ENABLED - Frame filters drop RTR frames."]
    #[inline(always)]
    pub fn fdrf(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Enable Parity checks in TXT Buffers and RX Buffer."]
    #[inline(always)]
    pub fn pchke(&mut self) -> crate::BitWriter<'_, MODE_SETTINGS_SPEC> {
        <crate::BitWriter<'_, MODE_SETTINGS_SPEC>>::new(self, 27)
    }
}
#[doc = "`MODE_SETTINGS` register"]
pub struct MODE_SETTINGS_SPEC;
unsafe impl crate::RegisterSpec for MODE_SETTINGS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200_0210;
}
