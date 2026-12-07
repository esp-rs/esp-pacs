#[doc = "Register `ROOT_CLK_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ROOT_CLK_CTRL0` writer"]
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
    #[doc = "Bits 0:3 - Reserved"]
    #[inline(always)]
    pub fn cpuicm_delay_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn soc_clk_div_update(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:12 - Reserved"]
    #[inline(always)]
    pub fn cpu_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0xff) as u8)
    }
    #[doc = "Bits 13:20 - Reserved"]
    #[inline(always)]
    pub fn cpu_clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0xff) as u8)
    }
    #[doc = "Bits 21:28 - Reserved"]
    #[inline(always)]
    pub fn cpu_clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Reserved"]
    #[inline(always)]
    pub fn cpuicm_delay_num(&mut self) -> crate::FieldWriter<'_, ROOT_CLK_CTRL0_SPEC, 4> {
        <crate::FieldWriter<'_, ROOT_CLK_CTRL0_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn soc_clk_div_update(&mut self) -> crate::BitWriter<'_, ROOT_CLK_CTRL0_SPEC> {
        <crate::BitWriter<'_, ROOT_CLK_CTRL0_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:12 - Reserved"]
    #[inline(always)]
    pub fn cpu_clk_div_num(&mut self) -> crate::FieldWriter<'_, ROOT_CLK_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, ROOT_CLK_CTRL0_SPEC, 8>>::new(self, 5)
    }
    #[doc = "Bits 13:20 - Reserved"]
    #[inline(always)]
    pub fn cpu_clk_div_numerator(&mut self) -> crate::FieldWriter<'_, ROOT_CLK_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, ROOT_CLK_CTRL0_SPEC, 8>>::new(self, 13)
    }
    #[doc = "Bits 21:28 - Reserved"]
    #[inline(always)]
    pub fn cpu_clk_div_denominator(&mut self) -> crate::FieldWriter<'_, ROOT_CLK_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, ROOT_CLK_CTRL0_SPEC, 8>>::new(self, 21)
    }
}
#[doc = "`ROOT_CLK_CTRL0` register"]
pub struct ROOT_CLK_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for ROOT_CLK_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
