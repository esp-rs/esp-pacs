#[doc = "Register `DCTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DCTL` writer"]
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
    pub fn rmtwkupsig(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sftdiscon(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn gnpinnaksts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn goutnaksts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn tstctl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 7) as u8)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pwronprgdone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 13:14"]
    #[inline(always)]
    pub fn gmc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 3) as u8)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ignrfrmnum(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn nakonbble(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn encountonbna(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn deepsleepbeslreject(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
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
    pub fn rmtwkupsig(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sftdiscon(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 4:6"]
    #[inline(always)]
    pub fn tstctl(&mut self) -> crate::FieldWriter<'_, DCTL_SPEC, 3> {
        <crate::FieldWriter<'_, DCTL_SPEC, 3>>::new(self, 4)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn sgnpinnak(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn cgnpinnak(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn sgoutnak(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn cgoutnak(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pwronprgdone(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 13:14"]
    #[inline(always)]
    pub fn gmc(&mut self) -> crate::FieldWriter<'_, DCTL_SPEC, 2> {
        <crate::FieldWriter<'_, DCTL_SPEC, 2>>::new(self, 13)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn ignrfrmnum(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn nakonbble(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn encountonbna(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn deepsleepbeslreject(&mut self) -> crate::BitWriter<'_, DCTL_SPEC> {
        <crate::BitWriter<'_, DCTL_SPEC>>::new(self, 18)
    }
}
#[doc = "`DCTL` register"]
pub struct DCTL_SPEC;
unsafe impl crate::RegisterSpec for DCTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2000;
}
