#[doc = "Register `SWHSSRC0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SWHSSRC0` writer"]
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
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_swhs_req_src(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn ch1_swhs_sglreq_src(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn ch1_swhs_lst_src(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - NA"]
    #[inline(always)]
    pub fn ch1_swhs_req_src(&mut self) -> crate::BitWriter<'_, SWHSSRC0_SPEC> {
        <crate::BitWriter<'_, SWHSSRC0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ch1_swhs_req_src_we(&mut self) -> crate::BitWriter<'_, SWHSSRC0_SPEC> {
        <crate::BitWriter<'_, SWHSSRC0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - NA"]
    #[inline(always)]
    pub fn ch1_swhs_sglreq_src(&mut self) -> crate::BitWriter<'_, SWHSSRC0_SPEC> {
        <crate::BitWriter<'_, SWHSSRC0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - NA"]
    #[inline(always)]
    pub fn ch1_swhs_sglreq_src_we(&mut self) -> crate::BitWriter<'_, SWHSSRC0_SPEC> {
        <crate::BitWriter<'_, SWHSSRC0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - NA"]
    #[inline(always)]
    pub fn ch1_swhs_lst_src(&mut self) -> crate::BitWriter<'_, SWHSSRC0_SPEC> {
        <crate::BitWriter<'_, SWHSSRC0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn ch1_swhs_lst_src_we(&mut self) -> crate::BitWriter<'_, SWHSSRC0_SPEC> {
        <crate::BitWriter<'_, SWHSSRC0_SPEC>>::new(self, 5)
    }
}
#[doc = "`SWHSSRC0` register"]
pub struct SWHSSRC0_SPEC;
unsafe impl crate::RegisterSpec for SWHSSRC0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
