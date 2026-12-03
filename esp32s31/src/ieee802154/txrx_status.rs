#[doc = "Register `TXRX_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TXRX_STATUS` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn txrx_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tx_proc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rx_proc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn ed_proc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn ed_trigger_tx_proc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rx_timeout(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn rf_ctrl_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn last_tx_ant(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn last_rx_ant(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn txrx_state(&mut self) -> crate::FieldWriter<'_, TXRX_STATUS_SPEC, 4> {
        <crate::FieldWriter<'_, TXRX_STATUS_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn tx_proc(&mut self) -> crate::BitWriter<'_, TXRX_STATUS_SPEC> {
        <crate::BitWriter<'_, TXRX_STATUS_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn rx_proc(&mut self) -> crate::BitWriter<'_, TXRX_STATUS_SPEC> {
        <crate::BitWriter<'_, TXRX_STATUS_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn ed_proc(&mut self) -> crate::BitWriter<'_, TXRX_STATUS_SPEC> {
        <crate::BitWriter<'_, TXRX_STATUS_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn ed_trigger_tx_proc(&mut self) -> crate::BitWriter<'_, TXRX_STATUS_SPEC> {
        <crate::BitWriter<'_, TXRX_STATUS_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rx_timeout(&mut self) -> crate::BitWriter<'_, TXRX_STATUS_SPEC> {
        <crate::BitWriter<'_, TXRX_STATUS_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 16:19"]
    #[inline(always)]
    pub fn rf_ctrl_state(&mut self) -> crate::FieldWriter<'_, TXRX_STATUS_SPEC, 4> {
        <crate::FieldWriter<'_, TXRX_STATUS_SPEC, 4>>::new(self, 16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn last_tx_ant(&mut self) -> crate::BitWriter<'_, TXRX_STATUS_SPEC> {
        <crate::BitWriter<'_, TXRX_STATUS_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn last_rx_ant(&mut self) -> crate::BitWriter<'_, TXRX_STATUS_SPEC> {
        <crate::BitWriter<'_, TXRX_STATUS_SPEC>>::new(self, 21)
    }
}
#[doc = "`TXRX_STATUS` register"]
pub struct TXRX_STATUS_SPEC;
unsafe impl crate::RegisterSpec for TXRX_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
