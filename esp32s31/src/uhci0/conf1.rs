#[doc = "Register `CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF1` writer"]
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
    #[doc = "Bit 0 - Configures whether or not to enable header checksum validation when UHCI receives a data packet.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn check_sum_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable the sequence number check when UHCI receives a data packet.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn check_seq_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable CRC calculation.\\\\ 0: Disable\\\\ 1: Enable\\\\ Valid only when the Data Integrity Check Present bit in UHCI packet is 1.\\\\"]
    #[inline(always)]
    pub fn crc_disable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures whether or not to save the packet header when UHCI receives a data packet.\\\\ 0: Not save\\\\ 1: Save\\\\"]
    #[inline(always)]
    pub fn save_head(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to encode the data packet with a checksum.\\\\ 0: Not use checksum\\\\ 1: Use checksum\\\\"]
    #[inline(always)]
    pub fn tx_check_sum_re(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to encode the data packet with an acknowledgment when a reliable packet is to be transmitted.\\\\ 0: Not use acknowledgement\\\\ 1: Use acknowledgement\\\\"]
    #[inline(always)]
    pub fn tx_ack_num_re(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to put the UHCI encoder state machine to ST_SW_WAIT state.\\\\ 0: No\\\\ 1: Yes\\\\"]
    #[inline(always)]
    pub fn wait_sw_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether or not to enable header checksum validation when UHCI receives a data packet.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn check_sum_en(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures whether or not to enable the sequence number check when UHCI receives a data packet.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn check_seq_en(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable CRC calculation.\\\\ 0: Disable\\\\ 1: Enable\\\\ Valid only when the Data Integrity Check Present bit in UHCI packet is 1.\\\\"]
    #[inline(always)]
    pub fn crc_disable(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures whether or not to save the packet header when UHCI receives a data packet.\\\\ 0: Not save\\\\ 1: Save\\\\"]
    #[inline(always)]
    pub fn save_head(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to encode the data packet with a checksum.\\\\ 0: Not use checksum\\\\ 1: Use checksum\\\\"]
    #[inline(always)]
    pub fn tx_check_sum_re(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to encode the data packet with an acknowledgment when a reliable packet is to be transmitted.\\\\ 0: Not use acknowledgement\\\\ 1: Use acknowledgement\\\\"]
    #[inline(always)]
    pub fn tx_ack_num_re(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 7 - Configures whether or not to put the UHCI encoder state machine to ST_SW_WAIT state.\\\\ 0: No\\\\ 1: Yes\\\\"]
    #[inline(always)]
    pub fn wait_sw_start(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Write 1 to send data packets when the encoder state machine is in ST_SW_WAIT state."]
    #[inline(always)]
    pub fn sw_start(&mut self) -> crate::BitWriter<'_, CONF1_SPEC> {
        <crate::BitWriter<'_, CONF1_SPEC>>::new(self, 8)
    }
}
#[doc = "`CONF1` register"]
pub struct CONF1_SPEC;
unsafe impl crate::RegisterSpec for CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x33;
}
