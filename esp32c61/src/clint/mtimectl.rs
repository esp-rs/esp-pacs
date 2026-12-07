#[doc = "Register `MTIMECTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MTIMECTL` writer"]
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
    #[doc = "Bit 0 - Configures whether to enable the system counter. This bit is implemented in the CLINT of core 0 only."]
    #[inline(always)]
    pub fn mtime_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set by hardware when the system counter reaches its maximum value. Software can clear this bit by writing 0 to it."]
    #[inline(always)]
    pub fn mtime_ovf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3 - Configures the sampling mode of MTIME, to allow reading the 64-bit counter value consistently."]
    #[inline(always)]
    pub fn mtime_sam(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the system counter. This bit is implemented in the CLINT of core 0 only."]
    #[inline(always)]
    pub fn mtime_en(&mut self) -> crate::BitWriter<'_, MTIMECTL_SPEC> {
        <crate::BitWriter<'_, MTIMECTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set by hardware when the system counter reaches its maximum value. Software can clear this bit by writing 0 to it."]
    #[inline(always)]
    pub fn mtime_ovf(&mut self) -> crate::BitWriter<'_, MTIMECTL_SPEC> {
        <crate::BitWriter<'_, MTIMECTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3 - Configures the sampling mode of MTIME, to allow reading the 64-bit counter value consistently."]
    #[inline(always)]
    pub fn mtime_sam(&mut self) -> crate::FieldWriter<'_, MTIMECTL_SPEC, 2> {
        <crate::FieldWriter<'_, MTIMECTL_SPEC, 2>>::new(self, 2)
    }
}
#[doc = "`MTIMECTL` register"]
pub struct MTIMECTL_SPEC;
unsafe impl crate::RegisterSpec for MTIMECTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
