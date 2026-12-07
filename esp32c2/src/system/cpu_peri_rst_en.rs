#[doc = "Register `CPU_PERI_RST_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_PERI_RST_EN` writer"]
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
    #[doc = "Bit 6 - Set 1 to let assist_debug module reset"]
    #[inline(always)]
    pub fn rst_en_assist_debug(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set 1 to let dedicated_gpio module reset"]
    #[inline(always)]
    pub fn rst_en_dedicated_gpio(&self) -> crate::BitReader {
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
    #[doc = "Bit 6 - Set 1 to let assist_debug module reset"]
    #[inline(always)]
    pub fn rst_en_assist_debug(&mut self) -> crate::BitWriter<'_, CPU_PERI_RST_EN_SPEC> {
        <crate::BitWriter<'_, CPU_PERI_RST_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set 1 to let dedicated_gpio module reset"]
    #[inline(always)]
    pub fn rst_en_dedicated_gpio(&mut self) -> crate::BitWriter<'_, CPU_PERI_RST_EN_SPEC> {
        <crate::BitWriter<'_, CPU_PERI_RST_EN_SPEC>>::new(self, 7)
    }
}
#[doc = "`CPU_PERI_RST_EN` register"]
pub struct CPU_PERI_RST_EN_SPEC;
unsafe impl crate::RegisterSpec for CPU_PERI_RST_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc0;
}
