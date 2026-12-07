#[doc = "Register `CLK_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_EN` writer"]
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
    #[doc = "Bits 0:30"]
    #[inline(always)]
    pub fn sys_date(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:30"]
    #[inline(always)]
    pub fn sys_date(&mut self) -> crate::FieldWriter<'_, CLK_EN_SPEC, 31, u32> {
        <crate::FieldWriter<'_, CLK_EN_SPEC, 31, u32>>::new(self, 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn sys_clk_en(&mut self) -> crate::BitWriter<'_, CLK_EN_SPEC> {
        <crate::BitWriter<'_, CLK_EN_SPEC>>::new(self, 31)
    }
}
#[doc = "`CLK_EN` register"]
pub struct CLK_EN_SPEC;
unsafe impl crate::RegisterSpec for CLK_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0250_7100;
}
