#[doc = "Register `CLK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn sel0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn sel1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn sel0(&mut self) -> crate::FieldWriter<'_, CLK_SPEC, 8> {
        <crate::FieldWriter<'_, CLK_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn sel1(&mut self) -> crate::FieldWriter<'_, CLK_SPEC, 8> {
        <crate::FieldWriter<'_, CLK_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn en(&mut self) -> crate::BitWriter<'_, CLK_SPEC> {
        <crate::BitWriter<'_, CLK_SPEC>>::new(self, 16)
    }
}
#[doc = "`CLK` register"]
pub struct CLK_SPEC;
unsafe impl crate::RegisterSpec for CLK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4052;
}
