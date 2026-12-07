#[doc = "Register `RESET_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RESET_EN` writer"]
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
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn lp_ble_timer_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn otp_dbg_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_uart_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn lp_io_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_ext_i2c_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_ana_i2c_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn efuse_reset_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn bus_reset_en(&mut self) -> crate::BitWriter<'_, RESET_EN_SPEC> {
        <crate::BitWriter<'_, RESET_EN_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - need_des"]
    #[inline(always)]
    pub fn lp_ble_timer_reset_en(&mut self) -> crate::BitWriter<'_, RESET_EN_SPEC> {
        <crate::BitWriter<'_, RESET_EN_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn otp_dbg_reset_en(&mut self) -> crate::BitWriter<'_, RESET_EN_SPEC> {
        <crate::BitWriter<'_, RESET_EN_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn lp_uart_reset_en(&mut self) -> crate::BitWriter<'_, RESET_EN_SPEC> {
        <crate::BitWriter<'_, RESET_EN_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn lp_io_reset_en(&mut self) -> crate::BitWriter<'_, RESET_EN_SPEC> {
        <crate::BitWriter<'_, RESET_EN_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_ext_i2c_reset_en(&mut self) -> crate::BitWriter<'_, RESET_EN_SPEC> {
        <crate::BitWriter<'_, RESET_EN_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn lp_ana_i2c_reset_en(&mut self) -> crate::BitWriter<'_, RESET_EN_SPEC> {
        <crate::BitWriter<'_, RESET_EN_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn efuse_reset_en(&mut self) -> crate::BitWriter<'_, RESET_EN_SPEC> {
        <crate::BitWriter<'_, RESET_EN_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn lp_cpu_reset_en(&mut self) -> crate::BitWriter<'_, RESET_EN_SPEC> {
        <crate::BitWriter<'_, RESET_EN_SPEC>>::new(self, 31)
    }
}
#[doc = "`RESET_EN` register"]
pub struct RESET_EN_SPEC;
unsafe impl crate::RegisterSpec for RESET_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
