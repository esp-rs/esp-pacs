#[doc = "Register `OUT_DATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_DATA` writer"]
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
    #[doc = "Bits 0:7 - set lp gpio output data"]
    #[inline(always)]
    pub fn out_data(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - set lp gpio output data"]
    #[inline(always)]
    pub fn out_data(&mut self) -> crate::FieldWriter<'_, OUT_DATA_SPEC, 8> {
        <crate::FieldWriter<'_, OUT_DATA_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`OUT_DATA` register"]
pub struct OUT_DATA_SPEC;
unsafe impl crate::RegisterSpec for OUT_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
