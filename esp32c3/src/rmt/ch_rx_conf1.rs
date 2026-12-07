#[doc = "Register `CH%s_RX_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%s_RX_CONF1` writer"]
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
    #[doc = "Bit 0 - reg_rx_en_ch2."]
    #[inline(always)]
    pub fn rx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 3 - reg_mem_owner_ch2."]
    #[inline(always)]
    pub fn mem_owner(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_rx_filter_en_ch2."]
    #[inline(always)]
    pub fn rx_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:12 - reg_rx_filter_thres_ch2."]
    #[inline(always)]
    pub fn rx_filter_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0xff) as u8)
    }
    #[doc = "Bit 13 - reg_mem_rx_wrap_en_ch2."]
    #[inline(always)]
    pub fn mem_rx_wrap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - reg_rx_en_ch2."]
    #[inline(always)]
    pub fn rx_en(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - reg_mem_wr_rst_ch2."]
    #[inline(always)]
    pub fn mem_wr_rst(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - reg_apb_mem_rst_ch2."]
    #[inline(always)]
    pub fn apb_mem_rst(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - reg_mem_owner_ch2."]
    #[inline(always)]
    pub fn mem_owner(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - reg_rx_filter_en_ch2."]
    #[inline(always)]
    pub fn rx_filter_en(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:12 - reg_rx_filter_thres_ch2."]
    #[inline(always)]
    pub fn rx_filter_thres(&mut self) -> crate::FieldWriter<'_, CH_RX_CONF1_SPEC, 8> {
        <crate::FieldWriter<'_, CH_RX_CONF1_SPEC, 8>>::new(self, 5)
    }
    #[doc = "Bit 13 - reg_mem_rx_wrap_en_ch2."]
    #[inline(always)]
    pub fn mem_rx_wrap_en(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - reg_afifo_rst_ch2."]
    #[inline(always)]
    pub fn afifo_rst(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - reg_conf_update_ch2."]
    #[inline(always)]
    pub fn conf_update(&mut self) -> crate::BitWriter<'_, CH_RX_CONF1_SPEC> {
        <crate::BitWriter<'_, CH_RX_CONF1_SPEC>>::new(self, 15)
    }
}
#[doc = "`CH%s_RX_CONF1` register"]
pub struct CH_RX_CONF1_SPEC;
unsafe impl crate::RegisterSpec for CH_RX_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01e8;
}
