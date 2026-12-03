#[doc = "Register `OUT_ARB_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_ARB_CONFIG` writer"]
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
    #[doc = "Bits 0:15 - Set the max number of timeout count of arbiter"]
    #[inline(always)]
    pub fn out_arb_timeout_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - reserved"]
    #[inline(always)]
    pub fn out_weight_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:15 - Set the max number of timeout count of arbiter"]
    #[inline(always)]
    pub fn out_arb_timeout_num(&mut self) -> crate::FieldWriter<'_, OUT_ARB_CONFIG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, OUT_ARB_CONFIG_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16 - reserved"]
    #[inline(always)]
    pub fn out_weight_en(&mut self) -> crate::BitWriter<'_, OUT_ARB_CONFIG_SPEC> {
        <crate::BitWriter<'_, OUT_ARB_CONFIG_SPEC>>::new(self, 16)
    }
}
#[doc = "`OUT_ARB_CONFIG` register"]
pub struct OUT_ARB_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for OUT_ARB_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
