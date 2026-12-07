#[doc = "Register `AXI_QOS0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AXI_QOS0` writer"]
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
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn ch1_axi_awqos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - NA"]
    #[inline(always)]
    pub fn ch1_axi_arqos(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - NA"]
    #[inline(always)]
    pub fn ch1_axi_awqos(&mut self) -> crate::FieldWriter<'_, AXI_QOS0_SPEC, 4> {
        <crate::FieldWriter<'_, AXI_QOS0_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - NA"]
    #[inline(always)]
    pub fn ch1_axi_arqos(&mut self) -> crate::FieldWriter<'_, AXI_QOS0_SPEC, 4> {
        <crate::FieldWriter<'_, AXI_QOS0_SPEC, 4>>::new(self, 4)
    }
}
#[doc = "`AXI_QOS0` register"]
pub struct AXI_QOS0_SPEC;
unsafe impl crate::RegisterSpec for AXI_QOS0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
