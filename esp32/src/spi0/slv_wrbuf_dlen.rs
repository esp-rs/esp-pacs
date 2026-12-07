#[doc = "Register `SLV_WRBUF_DLEN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLV_WRBUF_DLEN` writer"]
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
    #[doc = "Bits 0:23 - In the slave mode it is the length in bits for write-buffer operations. The register value shall be (bit_num-1)."]
    #[inline(always)]
    pub fn slv_wrbuf_dbitlen(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:23 - In the slave mode it is the length in bits for write-buffer operations. The register value shall be (bit_num-1)."]
    #[inline(always)]
    pub fn slv_wrbuf_dbitlen(&mut self) -> crate::FieldWriter<'_, SLV_WRBUF_DLEN_SPEC, 24, u32> {
        <crate::FieldWriter<'_, SLV_WRBUF_DLEN_SPEC, 24, u32>>::new(self, 0)
    }
}
#[doc = "`SLV_WRBUF_DLEN` register"]
pub struct SLV_WRBUF_DLEN_SPEC;
unsafe impl crate::RegisterSpec for SLV_WRBUF_DLEN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
