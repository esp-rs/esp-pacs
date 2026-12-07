#[doc = "Register `AE_WIN_RECIPROCAL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AE_WIN_RECIPROCAL` writer"]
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
    #[doc = "Bits 0:19 - this field configures the reciprocal of each subwin_pixnum, 20bit fraction"]
    #[inline(always)]
    pub fn ae_subwin_recip(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - this field configures the reciprocal of each subwin_pixnum, 20bit fraction"]
    #[inline(always)]
    pub fn ae_subwin_recip(&mut self) -> crate::FieldWriter<'_, AE_WIN_RECIPROCAL_SPEC, 20, u32> {
        <crate::FieldWriter<'_, AE_WIN_RECIPROCAL_SPEC, 20, u32>>::new(self, 0)
    }
}
#[doc = "`AE_WIN_RECIPROCAL` register"]
pub struct AE_WIN_RECIPROCAL_SPEC;
unsafe impl crate::RegisterSpec for AE_WIN_RECIPROCAL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
