#[doc = "Register `RX_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_STATUS` writer"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn filter_fail_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:8"]
    #[inline(always)]
    pub fn rx_abort_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn rx_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn cur_ch_index(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn preamble_match(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn sfd_match(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn filter_fail_status(&mut self) -> crate::FieldWriter<'_, RX_STATUS_SPEC, 4> {
        <crate::FieldWriter<'_, RX_STATUS_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:8"]
    #[inline(always)]
    pub fn rx_abort_status(&mut self) -> crate::FieldWriter<'_, RX_STATUS_SPEC, 5> {
        <crate::FieldWriter<'_, RX_STATUS_SPEC, 5>>::new(self, 4)
    }
    #[doc = "Bits 16:18"]
    #[inline(always)]
    pub fn rx_state(&mut self) -> crate::FieldWriter<'_, RX_STATUS_SPEC, 3> {
        <crate::FieldWriter<'_, RX_STATUS_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn cur_ch_index(&mut self) -> crate::BitWriter<'_, RX_STATUS_SPEC> {
        <crate::BitWriter<'_, RX_STATUS_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn preamble_match(&mut self) -> crate::BitWriter<'_, RX_STATUS_SPEC> {
        <crate::BitWriter<'_, RX_STATUS_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn sfd_match(&mut self) -> crate::BitWriter<'_, RX_STATUS_SPEC> {
        <crate::BitWriter<'_, RX_STATUS_SPEC>>::new(self, 21)
    }
}
#[doc = "`RX_STATUS` register"]
pub struct RX_STATUS_SPEC;
unsafe impl crate::RegisterSpec for RX_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
