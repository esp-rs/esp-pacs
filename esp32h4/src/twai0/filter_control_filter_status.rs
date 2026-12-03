#[doc = "Register `FILTER_CONTROL_FILTER_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_CONTROL_FILTER_STATUS` writer"]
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
    #[doc = "Bit 0 - CAN Basic Frame is accepted by filter A."]
    #[inline(always)]
    pub fn fanb(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - CAN Extended Frame is accepted by Filter A."]
    #[inline(always)]
    pub fn fane(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - CAN FD Basic Frame is accepted by filter A."]
    #[inline(always)]
    pub fn fafb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - CAN FD Extended Frame is accepted by filter A."]
    #[inline(always)]
    pub fn fafe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - CAN Basic Frame is accepted by filter B."]
    #[inline(always)]
    pub fn fbnb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - CAN Extended Frame is accepted by Filter B."]
    #[inline(always)]
    pub fn fbne(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - CAN FD Basic Frame is accepted by filter B."]
    #[inline(always)]
    pub fn fbfb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - CAN FD Extended Frame is accepted by filter B."]
    #[inline(always)]
    pub fn fbfe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - CAN Basic Frame is accepted by filter C."]
    #[inline(always)]
    pub fn fcnb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - CAN Extended Frame is accepted by Filter C."]
    #[inline(always)]
    pub fn fcne(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - CAN FD Basic Frame is accepted by filter C."]
    #[inline(always)]
    pub fn fcfb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - CAN FD Extended Frame is accepted by filter C."]
    #[inline(always)]
    pub fn fcfe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - CAN Basic Frame is accepted by Range filter."]
    #[inline(always)]
    pub fn frnb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - CAN Extended Frame is accepted by Range filter."]
    #[inline(always)]
    pub fn frne(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - CAN FD Basic Frame is accepted by Range filter."]
    #[inline(always)]
    pub fn frfb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - CAN FD Extended Frame is accepted by Range filter."]
    #[inline(always)]
    pub fn frfe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Logic 1 when Filter A is available. Otherwise logic 0."]
    #[inline(always)]
    pub fn sfa(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Logic 1 when Filter B is available. Otherwise logic 0."]
    #[inline(always)]
    pub fn sfb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Logic 1 when Filter C is available. Otherwise logic 0."]
    #[inline(always)]
    pub fn sfc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Logic 1 when Range Filter is available. Otherwise logic 0."]
    #[inline(always)]
    pub fn sfr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - CAN Basic Frame is accepted by filter A."]
    #[inline(always)]
    pub fn fanb(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - CAN Extended Frame is accepted by Filter A."]
    #[inline(always)]
    pub fn fane(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - CAN FD Basic Frame is accepted by filter A."]
    #[inline(always)]
    pub fn fafb(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - CAN FD Extended Frame is accepted by filter A."]
    #[inline(always)]
    pub fn fafe(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - CAN Basic Frame is accepted by filter B."]
    #[inline(always)]
    pub fn fbnb(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - CAN Extended Frame is accepted by Filter B."]
    #[inline(always)]
    pub fn fbne(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - CAN FD Basic Frame is accepted by filter B."]
    #[inline(always)]
    pub fn fbfb(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - CAN FD Extended Frame is accepted by filter B."]
    #[inline(always)]
    pub fn fbfe(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - CAN Basic Frame is accepted by filter C."]
    #[inline(always)]
    pub fn fcnb(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - CAN Extended Frame is accepted by Filter C."]
    #[inline(always)]
    pub fn fcne(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - CAN FD Basic Frame is accepted by filter C."]
    #[inline(always)]
    pub fn fcfb(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - CAN FD Extended Frame is accepted by filter C."]
    #[inline(always)]
    pub fn fcfe(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - CAN Basic Frame is accepted by Range filter."]
    #[inline(always)]
    pub fn frnb(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - CAN Extended Frame is accepted by Range filter."]
    #[inline(always)]
    pub fn frne(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - CAN FD Basic Frame is accepted by Range filter."]
    #[inline(always)]
    pub fn frfb(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - CAN FD Extended Frame is accepted by Range filter."]
    #[inline(always)]
    pub fn frfe(&mut self) -> crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC> {
        <crate::BitWriter<'_, FILTER_CONTROL_FILTER_STATUS_SPEC>>::new(self, 15)
    }
}
#[doc = "`FILTER_CONTROL_FILTER_STATUS` register"]
pub struct FILTER_CONTROL_FILTER_STATUS_SPEC;
unsafe impl crate::RegisterSpec for FILTER_CONTROL_FILTER_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x000f_000f;
}
