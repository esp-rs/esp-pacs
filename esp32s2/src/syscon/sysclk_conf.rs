#[doc = "Register `SYSCLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYSCLK_CONF` writer"]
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
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn clk_320m_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rst_tick_cnt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn clk_320m_en(&mut self) -> crate::BitWriter<'_, SYSCLK_CONF_SPEC> {
        <crate::BitWriter<'_, SYSCLK_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, SYSCLK_CONF_SPEC> {
        <crate::BitWriter<'_, SYSCLK_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn rst_tick_cnt(&mut self) -> crate::BitWriter<'_, SYSCLK_CONF_SPEC> {
        <crate::BitWriter<'_, SYSCLK_CONF_SPEC>>::new(self, 12)
    }
}
#[doc = "`SYSCLK_CONF` register"]
pub struct SYSCLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for SYSCLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
