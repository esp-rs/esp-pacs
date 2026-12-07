#[doc = "Register `MISO_DLEN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MISO_DLEN` writer"]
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
    #[doc = "Bits 0:22 - The length in bits of read-data. The register value shall be (bit_num-1). Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_miso_dbitlen(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x007f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:22 - The length in bits of read-data. The register value shall be (bit_num-1). Can be configured in CONF state."]
    #[inline(always)]
    pub fn usr_miso_dbitlen(&mut self) -> crate::FieldWriter<'_, MISO_DLEN_SPEC, 23, u32> {
        <crate::FieldWriter<'_, MISO_DLEN_SPEC, 23, u32>>::new(self, 0)
    }
}
#[doc = "`MISO_DLEN` register"]
pub struct MISO_DLEN_SPEC;
unsafe impl crate::RegisterSpec for MISO_DLEN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
