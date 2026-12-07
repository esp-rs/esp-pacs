#[doc = "Register `CMD_MODE_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CMD_MODE_CFG` writer"]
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
    pub fn tear_fx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ack_rqst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn gen_sw_0p_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn gen_sw_1p_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn gen_sw_2p_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn gen_sr_0p_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn gen_sr_1p_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn gen_sr_2p_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn gen_lw_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn dcs_sw_0p_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn dcs_sw_1p_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn dcs_sr_0p_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn dcs_lw_tx(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 24 - NA"]
    #[inline(always)]
    pub fn max_rd_pkt_size(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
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
    pub fn tear_fx_en(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - NA"]
    #[inline(always)]
    pub fn ack_rqst_en(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 8 - NA"]
    #[inline(always)]
    pub fn gen_sw_0p_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - NA"]
    #[inline(always)]
    pub fn gen_sw_1p_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - NA"]
    #[inline(always)]
    pub fn gen_sw_2p_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn gen_sr_0p_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - NA"]
    #[inline(always)]
    pub fn gen_sr_1p_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - NA"]
    #[inline(always)]
    pub fn gen_sr_2p_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - NA"]
    #[inline(always)]
    pub fn gen_lw_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 16 - NA"]
    #[inline(always)]
    pub fn dcs_sw_0p_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn dcs_sw_1p_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - NA"]
    #[inline(always)]
    pub fn dcs_sr_0p_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - NA"]
    #[inline(always)]
    pub fn dcs_lw_tx(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 24 - NA"]
    #[inline(always)]
    pub fn max_rd_pkt_size(&mut self) -> crate::BitWriter<'_, CMD_MODE_CFG_SPEC> {
        <crate::BitWriter<'_, CMD_MODE_CFG_SPEC>>::new(self, 24)
    }
}
#[doc = "`CMD_MODE_CFG` register"]
pub struct CMD_MODE_CFG_SPEC;
unsafe impl crate::RegisterSpec for CMD_MODE_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
