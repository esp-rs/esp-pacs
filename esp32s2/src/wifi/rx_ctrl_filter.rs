#[doc = "Register `RX_CTRL_FILTER%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_CTRL_FILTER%s` writer"]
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
    #[doc = "Bit 23 - Filter Control Wrapper frames"]
    #[inline(always)]
    pub fn control_wrapper(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Filter Block ACK Request frames"]
    #[inline(always)]
    pub fn block_ack_request(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - Filter Block ACK frames"]
    #[inline(always)]
    pub fn block_ack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Filter PS-Poll frames"]
    #[inline(always)]
    pub fn ps_poll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - Filter RTS frames"]
    #[inline(always)]
    pub fn rts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - Filter CTS frames"]
    #[inline(always)]
    pub fn cts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Filter ACK frames"]
    #[inline(always)]
    pub fn ack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Filter CF-End frames"]
    #[inline(always)]
    pub fn cf_end(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Filter CF-End+CF-Ack frames"]
    #[inline(always)]
    pub fn cf_end_cf_ack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 23 - Filter Control Wrapper frames"]
    #[inline(always)]
    pub fn control_wrapper(&mut self) -> crate::BitWriter<'_, RX_CTRL_FILTER_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_FILTER_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Filter Block ACK Request frames"]
    #[inline(always)]
    pub fn block_ack_request(&mut self) -> crate::BitWriter<'_, RX_CTRL_FILTER_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_FILTER_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25 - Filter Block ACK frames"]
    #[inline(always)]
    pub fn block_ack(&mut self) -> crate::BitWriter<'_, RX_CTRL_FILTER_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_FILTER_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - Filter PS-Poll frames"]
    #[inline(always)]
    pub fn ps_poll(&mut self) -> crate::BitWriter<'_, RX_CTRL_FILTER_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_FILTER_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - Filter RTS frames"]
    #[inline(always)]
    pub fn rts(&mut self) -> crate::BitWriter<'_, RX_CTRL_FILTER_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_FILTER_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28 - Filter CTS frames"]
    #[inline(always)]
    pub fn cts(&mut self) -> crate::BitWriter<'_, RX_CTRL_FILTER_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_FILTER_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Filter ACK frames"]
    #[inline(always)]
    pub fn ack(&mut self) -> crate::BitWriter<'_, RX_CTRL_FILTER_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_FILTER_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Filter CF-End frames"]
    #[inline(always)]
    pub fn cf_end(&mut self) -> crate::BitWriter<'_, RX_CTRL_FILTER_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_FILTER_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Filter CF-End+CF-Ack frames"]
    #[inline(always)]
    pub fn cf_end_cf_ack(&mut self) -> crate::BitWriter<'_, RX_CTRL_FILTER_SPEC> {
        <crate::BitWriter<'_, RX_CTRL_FILTER_SPEC>>::new(self, 31)
    }
}
#[doc = "`RX_CTRL_FILTER%s` register"]
pub struct RX_CTRL_FILTER_SPEC;
unsafe impl crate::RegisterSpec for RX_CTRL_FILTER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
