#[doc = "Register `TO_CNT_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TO_CNT_CFG` writer"]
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
    #[doc = "Bits 0:15 - NA"]
    #[inline(always)]
    pub fn lprx_to_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - NA"]
    #[inline(always)]
    pub fn hstx_to_cnt(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - NA"]
    #[inline(always)]
    pub fn lprx_to_cnt(&mut self) -> crate::FieldWriter<'_, TO_CNT_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TO_CNT_CFG_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - NA"]
    #[inline(always)]
    pub fn hstx_to_cnt(&mut self) -> crate::FieldWriter<'_, TO_CNT_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TO_CNT_CFG_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`TO_CNT_CFG` register"]
pub struct TO_CNT_CFG_SPEC;
unsafe impl crate::RegisterSpec for TO_CNT_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
