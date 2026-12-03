#[doc = "Register `CLK_OUT_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_OUT_EN` writer"]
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
    #[doc = "Bit 0 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk20_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk22_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk44_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_bb_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk80_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk160_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_320m_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_adc_inf_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_dac_cpu_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk40x_bb_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_xtal_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk20_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk22_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk44_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_bb_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk80_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk160_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_320m_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_adc_inf_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_dac_cpu_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk40x_bb_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - ******* Description ***********"]
    #[inline(always)]
    pub fn clk_xtal_oen(&mut self) -> crate::BitWriter<'_, CLK_OUT_EN_SPEC> {
        <crate::BitWriter<'_, CLK_OUT_EN_SPEC>>::new(self, 10)
    }
}
#[doc = "`CLK_OUT_EN` register"]
pub struct CLK_OUT_EN_SPEC;
unsafe impl crate::RegisterSpec for CLK_OUT_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07ff;
}
