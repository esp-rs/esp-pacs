#[doc = "Register `VDD_SOURCE_CNTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `VDD_SOURCE_CNTL` writer"]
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
    #[doc = "Bits 0:5 - need_des"]
    #[inline(always)]
    pub fn detmode_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - need_des"]
    #[inline(always)]
    pub fn detmode_sel(&mut self) -> crate::FieldWriter<'_, VDD_SOURCE_CNTL_SPEC, 6> {
        <crate::FieldWriter<'_, VDD_SOURCE_CNTL_SPEC, 6>>::new(self, 0)
    }
}
#[doc = "`VDD_SOURCE_CNTL` register"]
pub struct VDD_SOURCE_CNTL_SPEC;
unsafe impl crate::RegisterSpec for VDD_SOURCE_CNTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3f;
}
