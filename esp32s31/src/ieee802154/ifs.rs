#[doc = "Register `IFS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IFS` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn sifs(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:14"]
    #[inline(always)]
    pub fn rx_wait_symdec_on_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x7f) as u8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rx_wait_symdec_on_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:25"]
    #[inline(always)]
    pub fn lifs(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn sifs(&mut self) -> crate::FieldWriter<'_, IFS_SPEC, 8> {
        <crate::FieldWriter<'_, IFS_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:14"]
    #[inline(always)]
    pub fn rx_wait_symdec_on_time(&mut self) -> crate::FieldWriter<'_, IFS_SPEC, 7> {
        <crate::FieldWriter<'_, IFS_SPEC, 7>>::new(self, 8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn rx_wait_symdec_on_ena(&mut self) -> crate::BitWriter<'_, IFS_SPEC> {
        <crate::BitWriter<'_, IFS_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:25"]
    #[inline(always)]
    pub fn lifs(&mut self) -> crate::FieldWriter<'_, IFS_SPEC, 10, u16> {
        <crate::FieldWriter<'_, IFS_SPEC, 10, u16>>::new(self, 16)
    }
}
#[doc = "`IFS` register"]
pub struct IFS_SPEC;
unsafe impl crate::RegisterSpec for IFS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
