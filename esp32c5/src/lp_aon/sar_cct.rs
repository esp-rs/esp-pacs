#[doc = "Register `SAR_CCT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_CCT` writer"]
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
    #[doc = "Bits 29:31 - configure sar cct"]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 29:31 - configure sar cct"]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&mut self) -> crate::FieldWriter<'_, SAR_CCT_SPEC, 3> {
        <crate::FieldWriter<'_, SAR_CCT_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`SAR_CCT` register"]
pub struct SAR_CCT_SPEC;
unsafe impl crate::RegisterSpec for SAR_CCT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
