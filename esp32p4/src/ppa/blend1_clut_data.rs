#[doc = "Register `BLEND1_CLUT_DATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEND1_CLUT_DATA` writer"]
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
    #[doc = "Bits 0:31 - Write and read data to/from CLUT RAM in foreground plane of blender engine through this field in fifo mode."]
    #[inline(always)]
    pub fn rdwr_word_blend1_clut(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Write and read data to/from CLUT RAM in foreground plane of blender engine through this field in fifo mode."]
    #[inline(always)]
    pub fn rdwr_word_blend1_clut(
        &mut self,
    ) -> crate::FieldWriter<'_, BLEND1_CLUT_DATA_SPEC, 32, u32> {
        <crate::FieldWriter<'_, BLEND1_CLUT_DATA_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`BLEND1_CLUT_DATA` register"]
pub struct BLEND1_CLUT_DATA_SPEC;
unsafe impl crate::RegisterSpec for BLEND1_CLUT_DATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
