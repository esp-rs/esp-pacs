#[doc = "Register `RST_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RST_EN` writer"]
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
    #[doc = "Bit 0 - Set 0 to reset hp_system_reg module"]
    #[inline(always)]
    pub fn hpsysreg_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set 0 to reset hp_system_reg module"]
    #[inline(always)]
    pub fn hpsysreg_rst_en(&mut self) -> crate::BitWriter<'_, RST_EN_SPEC> {
        <crate::BitWriter<'_, RST_EN_SPEC>>::new(self, 0)
    }
}
#[doc = "`RST_EN` register"]
pub struct RST_EN_SPEC;
unsafe impl crate::RegisterSpec for RST_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
