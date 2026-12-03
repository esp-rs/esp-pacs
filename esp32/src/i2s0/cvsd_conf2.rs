#[doc = "Register `CVSD_CONF2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CVSD_CONF2` writer"]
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
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn cvsd_k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn cvsd_j(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:15"]
    #[inline(always)]
    pub fn cvsd_beta(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 6) & 0x03ff) as u16)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn cvsd_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2"]
    #[inline(always)]
    pub fn cvsd_k(&mut self) -> crate::FieldWriter<'_, CVSD_CONF2_SPEC, 3> {
        <crate::FieldWriter<'_, CVSD_CONF2_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn cvsd_j(&mut self) -> crate::FieldWriter<'_, CVSD_CONF2_SPEC, 3> {
        <crate::FieldWriter<'_, CVSD_CONF2_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:15"]
    #[inline(always)]
    pub fn cvsd_beta(&mut self) -> crate::FieldWriter<'_, CVSD_CONF2_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CVSD_CONF2_SPEC, 10, u16>>::new(self, 6)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn cvsd_h(&mut self) -> crate::FieldWriter<'_, CVSD_CONF2_SPEC, 3> {
        <crate::FieldWriter<'_, CVSD_CONF2_SPEC, 3>>::new(self, 16)
    }
}
#[doc = "`CVSD_CONF2` register"]
pub struct CVSD_CONF2_SPEC;
unsafe impl crate::RegisterSpec for CVSD_CONF2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0005_02a4;
}
