#[doc = "Register `RX_RECOMB_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_RECOMB_CTRL` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable i2s rx data recombination."]
    #[inline(always)]
    pub fn rx_recomb_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - The channel number that i2s will extract the data into."]
    #[inline(always)]
    pub fn rx_recomb_ext_ch_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to enable i2s rx data recombination."]
    #[inline(always)]
    pub fn rx_recomb_en(&mut self) -> crate::BitWriter<'_, RX_RECOMB_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_RECOMB_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:2 - The channel number that i2s will extract the data into."]
    #[inline(always)]
    pub fn rx_recomb_ext_ch_num(&mut self) -> crate::FieldWriter<'_, RX_RECOMB_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, RX_RECOMB_CTRL_SPEC, 2>>::new(self, 1)
    }
    #[doc = "Bit 31 - Set this bit to update i2s data recombination configuration, must be performed after changing the config of any recombined-dma-channel."]
    #[inline(always)]
    pub fn rx_recomb_update(&mut self) -> crate::BitWriter<'_, RX_RECOMB_CTRL_SPEC> {
        <crate::BitWriter<'_, RX_RECOMB_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`RX_RECOMB_CTRL` register"]
pub struct RX_RECOMB_CTRL_SPEC;
unsafe impl crate::RegisterSpec for RX_RECOMB_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
