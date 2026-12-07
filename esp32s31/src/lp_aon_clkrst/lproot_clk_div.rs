#[doc = "Register `LPROOT_CLK_DIV` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LPROOT_CLK_DIV` writer"]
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
    #[doc = "Bits 0:2 - lp aon clock divide num"]
    #[inline(always)]
    pub fn lpaon_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:6 - lp peri clock divide num"]
    #[inline(always)]
    pub fn lpperi_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - lp aon clock divide num"]
    #[inline(always)]
    pub fn lpaon_clk_div_num(&mut self) -> crate::FieldWriter<'_, LPROOT_CLK_DIV_SPEC, 3> {
        <crate::FieldWriter<'_, LPROOT_CLK_DIV_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 4:6 - lp peri clock divide num"]
    #[inline(always)]
    pub fn lpperi_clk_div_num(&mut self) -> crate::FieldWriter<'_, LPROOT_CLK_DIV_SPEC, 3> {
        <crate::FieldWriter<'_, LPROOT_CLK_DIV_SPEC, 3>>::new(self, 4)
    }
}
#[doc = "`LPROOT_CLK_DIV` register"]
pub struct LPROOT_CLK_DIV_SPEC;
unsafe impl crate::RegisterSpec for LPROOT_CLK_DIV_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
