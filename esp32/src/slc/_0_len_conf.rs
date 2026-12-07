#[doc = "Register `_0_LEN_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `_0_LEN_CONF` writer"]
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
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn slc0_rx_packet_load_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn slc0_tx_packet_load_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn slc0_rx_new_pkt_ind(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn slc0_tx_new_pkt_ind(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19"]
    #[inline(always)]
    pub fn slc0_len_wdata(&mut self) -> crate::FieldWriter<'_, _0_LEN_CONF_SPEC, 20, u32> {
        <crate::FieldWriter<'_, _0_LEN_CONF_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn slc0_len_wr(&mut self) -> crate::BitWriter<'_, _0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, _0_LEN_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn slc0_len_inc(&mut self) -> crate::BitWriter<'_, _0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, _0_LEN_CONF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn slc0_len_inc_more(&mut self) -> crate::BitWriter<'_, _0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, _0_LEN_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn slc0_rx_packet_load_en(&mut self) -> crate::BitWriter<'_, _0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, _0_LEN_CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn slc0_tx_packet_load_en(&mut self) -> crate::BitWriter<'_, _0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, _0_LEN_CONF_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn slc0_rx_get_used_dscr(&mut self) -> crate::BitWriter<'_, _0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, _0_LEN_CONF_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn slc0_tx_get_used_dscr(&mut self) -> crate::BitWriter<'_, _0_LEN_CONF_SPEC> {
        <crate::BitWriter<'_, _0_LEN_CONF_SPEC>>::new(self, 26)
    }
}
#[doc = "`_0_LEN_CONF` register"]
pub struct _0_LEN_CONF_SPEC;
unsafe impl crate::RegisterSpec for _0_LEN_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
