#[doc = "Register `ZERO_DET_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ZERO_DET_CONF` writer"]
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
    #[doc = "Bit 0 - Set 1 to enable zero_det apb clock"]
    #[inline(always)]
    pub fn zero_det_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set 1 to reset zero_det module"]
    #[inline(always)]
    pub fn zero_det_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 1 to enable zero_det apb clock"]
    #[inline(always)]
    pub fn zero_det_clk_en(&mut self) -> crate::BitWriter<'_, ZERO_DET_CONF_SPEC> {
        <crate::BitWriter<'_, ZERO_DET_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set 1 to reset zero_det module"]
    #[inline(always)]
    pub fn zero_det_rst_en(&mut self) -> crate::BitWriter<'_, ZERO_DET_CONF_SPEC> {
        <crate::BitWriter<'_, ZERO_DET_CONF_SPEC>>::new(self, 1)
    }
}
#[doc = "`ZERO_DET_CONF` register"]
pub struct ZERO_DET_CONF_SPEC;
unsafe impl crate::RegisterSpec for ZERO_DET_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
