#[doc = "Register `RESET_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RESET_CTRL` writer"]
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
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn reg_cmd_buf_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn reg_resp_buf_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_tx_data_buf_buf_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn reg_rx_data_buf_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_ibi_data_buf_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn reg_ibi_status_buf_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn reg_core_soft_rst(&mut self) -> crate::BitWriter<'_, RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, RESET_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn reg_cmd_buf_rst(&mut self) -> crate::BitWriter<'_, RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, RESET_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn reg_resp_buf_rst(&mut self) -> crate::BitWriter<'_, RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, RESET_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn reg_tx_data_buf_buf_rst(&mut self) -> crate::BitWriter<'_, RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, RESET_CTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn reg_rx_data_buf_rst(&mut self) -> crate::BitWriter<'_, RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, RESET_CTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_ibi_data_buf_rst(&mut self) -> crate::BitWriter<'_, RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, RESET_CTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - NA"]
    #[inline(always)]
    pub fn reg_ibi_status_buf_rst(&mut self) -> crate::BitWriter<'_, RESET_CTRL_SPEC> {
        <crate::BitWriter<'_, RESET_CTRL_SPEC>>::new(self, 6)
    }
}
#[doc = "`RESET_CTRL` register"]
pub struct RESET_CTRL_SPEC;
unsafe impl crate::RegisterSpec for RESET_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
