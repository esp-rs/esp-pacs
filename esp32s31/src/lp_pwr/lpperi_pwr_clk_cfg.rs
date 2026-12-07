#[doc = "Register `LPPERI_PWR_CLK_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPPERI_PWR_CLK_CFG` writer"]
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
    #[doc = "Bits 0:1 - software configs LPPERI clk mode"]
    #[inline(always)]
    pub fn lpperi_sw_clk_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - software configs LPPERI pwr mode"]
    #[inline(always)]
    pub fn lpperi_sw_pwr_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - software configs LPPERI clk mode"]
    #[inline(always)]
    pub fn lpperi_sw_clk_mode(&mut self) -> crate::FieldWriter<'_, LPPERI_PWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, LPPERI_PWR_CLK_CFG_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - software configs LPPERI pwr mode"]
    #[inline(always)]
    pub fn lpperi_sw_pwr_mode(&mut self) -> crate::FieldWriter<'_, LPPERI_PWR_CLK_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, LPPERI_PWR_CLK_CFG_SPEC, 2>>::new(self, 2)
    }
}
#[doc = "`LPPERI_PWR_CLK_CFG` register"]
pub struct LPPERI_PWR_CLK_CFG_SPEC;
unsafe impl crate::RegisterSpec for LPPERI_PWR_CLK_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0b;
}
