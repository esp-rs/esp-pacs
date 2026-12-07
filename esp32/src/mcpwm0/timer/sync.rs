#[doc = "Register `SYNC` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYNC` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn synci_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn synco_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:19"]
    #[inline(always)]
    pub fn phase(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0xffff) as u16)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn phase_direction(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn synci_en(&mut self) -> crate::BitWriter<'_, SYNC_SPEC> {
        <crate::BitWriter<'_, SYNC_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sw(&mut self) -> crate::BitWriter<'_, SYNC_SPEC> {
        <crate::BitWriter<'_, SYNC_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:3"]
    #[inline(always)]
    pub fn synco_sel(&mut self) -> crate::FieldWriter<'_, SYNC_SPEC, 2> {
        <crate::FieldWriter<'_, SYNC_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:19"]
    #[inline(always)]
    pub fn phase(&mut self) -> crate::FieldWriter<'_, SYNC_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SYNC_SPEC, 16, u16>>::new(self, 4)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn phase_direction(&mut self) -> crate::BitWriter<'_, SYNC_SPEC> {
        <crate::BitWriter<'_, SYNC_SPEC>>::new(self, 20)
    }
}
#[doc = "`SYNC` register"]
pub struct SYNC_SPEC;
unsafe impl crate::RegisterSpec for SYNC_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
