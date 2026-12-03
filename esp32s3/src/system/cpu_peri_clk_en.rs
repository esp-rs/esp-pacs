#[doc = "Register `CPU_PERI_CLK_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_PERI_CLK_EN` writer"]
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
    #[doc = "Bit 6 - Set 1 to open assist_debug module clock"]
    #[inline(always)]
    pub fn assist_debug_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Set 1 to open dedicated_gpio module clk"]
    #[inline(always)]
    pub fn dedicated_gpio_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 6 - Set 1 to open assist_debug module clock"]
    #[inline(always)]
    pub fn assist_debug_clk_en(&mut self) -> crate::BitWriter<'_, CPU_PERI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, CPU_PERI_CLK_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Set 1 to open dedicated_gpio module clk"]
    #[inline(always)]
    pub fn dedicated_gpio_clk_en(&mut self) -> crate::BitWriter<'_, CPU_PERI_CLK_EN_SPEC> {
        <crate::BitWriter<'_, CPU_PERI_CLK_EN_SPEC>>::new(self, 7)
    }
}
#[doc = "`CPU_PERI_CLK_EN` register"]
pub struct CPU_PERI_CLK_EN_SPEC;
unsafe impl crate::RegisterSpec for CPU_PERI_CLK_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
