#[doc = "Register `COUNTER_RST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `COUNTER_RST` writer"]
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
    #[doc = "Bit 0 - Write 1 then write 0 to this bit to reset rx ch0 counter."]
    #[inline(always)]
    pub fn rx_ch0_exter_counter_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Write 1 then write 0 to this bit to reset rx ch1 counter."]
    #[inline(always)]
    pub fn rx_ch1_exter_counter_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Write 1 then write 0 to this bit to reset rx ch2 counter."]
    #[inline(always)]
    pub fn rx_ch2_inter_counter_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Write 1 then write 0 to this bit to reset rx ch5 counter."]
    #[inline(always)]
    pub fn rx_ch5_inter_counter_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 then write 0 to this bit to reset rx ch0 counter."]
    #[inline(always)]
    pub fn rx_ch0_exter_counter_rst(&mut self) -> crate::BitWriter<'_, COUNTER_RST_SPEC> {
        <crate::BitWriter<'_, COUNTER_RST_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Write 1 then write 0 to this bit to reset rx ch1 counter."]
    #[inline(always)]
    pub fn rx_ch1_exter_counter_rst(&mut self) -> crate::BitWriter<'_, COUNTER_RST_SPEC> {
        <crate::BitWriter<'_, COUNTER_RST_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Write 1 then write 0 to this bit to reset rx ch2 counter."]
    #[inline(always)]
    pub fn rx_ch2_inter_counter_rst(&mut self) -> crate::BitWriter<'_, COUNTER_RST_SPEC> {
        <crate::BitWriter<'_, COUNTER_RST_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Write 1 then write 0 to this bit to reset rx ch5 counter."]
    #[inline(always)]
    pub fn rx_ch5_inter_counter_rst(&mut self) -> crate::BitWriter<'_, COUNTER_RST_SPEC> {
        <crate::BitWriter<'_, COUNTER_RST_SPEC>>::new(self, 3)
    }
}
#[doc = "`COUNTER_RST` register"]
pub struct COUNTER_RST_SPEC;
unsafe impl crate::RegisterSpec for COUNTER_RST_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
