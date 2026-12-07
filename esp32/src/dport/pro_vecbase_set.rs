#[doc = "Register `PRO_VECBASE_SET` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_VECBASE_SET` writer"]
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
    #[doc = "Bits 0:21"]
    #[inline(always)]
    pub fn pro_out_vecbase(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21"]
    #[inline(always)]
    pub fn pro_out_vecbase(&mut self) -> crate::FieldWriter<'_, PRO_VECBASE_SET_SPEC, 22, u32> {
        <crate::FieldWriter<'_, PRO_VECBASE_SET_SPEC, 22, u32>>::new(self, 0)
    }
}
#[doc = "`PRO_VECBASE_SET` register"]
pub struct PRO_VECBASE_SET_SPEC;
unsafe impl crate::RegisterSpec for PRO_VECBASE_SET_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
