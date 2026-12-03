#[doc = "Register `GEN_HDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GEN_HDR` writer"]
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
    #[doc = "Bits 0:5 - NA"]
    #[inline(always)]
    pub fn gen_dt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:7 - NA"]
    #[inline(always)]
    pub fn gen_vc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:15 - NA"]
    #[inline(always)]
    pub fn gen_wc_lsbyte(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn gen_wc_msbyte(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - NA"]
    #[inline(always)]
    pub fn gen_dt(&mut self) -> crate::FieldWriter<'_, GEN_HDR_SPEC, 6> {
        <crate::FieldWriter<'_, GEN_HDR_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:7 - NA"]
    #[inline(always)]
    pub fn gen_vc(&mut self) -> crate::FieldWriter<'_, GEN_HDR_SPEC, 2> {
        <crate::FieldWriter<'_, GEN_HDR_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:15 - NA"]
    #[inline(always)]
    pub fn gen_wc_lsbyte(&mut self) -> crate::FieldWriter<'_, GEN_HDR_SPEC, 8> {
        <crate::FieldWriter<'_, GEN_HDR_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - NA"]
    #[inline(always)]
    pub fn gen_wc_msbyte(&mut self) -> crate::FieldWriter<'_, GEN_HDR_SPEC, 8> {
        <crate::FieldWriter<'_, GEN_HDR_SPEC, 8>>::new(self, 16)
    }
}
#[doc = "`GEN_HDR` register"]
pub struct GEN_HDR_SPEC;
unsafe impl crate::RegisterSpec for GEN_HDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
