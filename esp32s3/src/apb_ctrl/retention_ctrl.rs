#[doc = "Register `RETENTION_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RETENTION_CTRL` writer"]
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
    #[doc = "Bits 0:26 - ******* Description ***********"]
    #[inline(always)]
    pub fn retention_cpu_link_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x07ff_ffff)
    }
    #[doc = "Bit 27 - ******* Description ***********"]
    #[inline(always)]
    pub fn nobypass_cpu_iso_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:26 - ******* Description ***********"]
    #[inline(always)]
    pub fn retention_cpu_link_addr(
        &mut self,
    ) -> crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 27, u32> {
        <crate::FieldWriter<'_, RETENTION_CTRL_SPEC, 27, u32>>::new(self, 0)
    }
    #[doc = "Bit 27 - ******* Description ***********"]
    #[inline(always)]
    pub fn nobypass_cpu_iso_rst(&mut self) -> crate::BitWriter<'_, RETENTION_CTRL_SPEC> {
        <crate::BitWriter<'_, RETENTION_CTRL_SPEC>>::new(self, 27)
    }
}
#[doc = "`RETENTION_CTRL` register"]
pub struct RETENTION_CTRL_SPEC;
unsafe impl crate::RegisterSpec for RETENTION_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
