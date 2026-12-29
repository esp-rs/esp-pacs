#[doc = "Register `CH%s_TX_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%s_TX_CONF0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "reg_carrier_out_lv_ch0.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CARRIER_OUT_LV {
    #[doc = "0: Add carrier wave on low level."]
    Low  = 0,
    #[doc = "1: Add carrier wave on high level."]
    High = 1,
}
impl From<CARRIER_OUT_LV> for bool {
    #[inline(always)]
    fn from(variant: CARRIER_OUT_LV) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CARRIER_OUT_LV> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CARRIER_OUT_LV {
        match self.bits {
            false => CARRIER_OUT_LV::Low,
            true => CARRIER_OUT_LV::High,
        }
    }
    #[doc = "Add carrier wave on low level."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == CARRIER_OUT_LV::Low
    }
    #[doc = "Add carrier wave on high level."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == CARRIER_OUT_LV::High
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CARRIER_OUT_LV>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Add carrier wave on low level."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(CARRIER_OUT_LV::Low)
    }
    #[doc = "Add carrier wave on high level."]
    #[inline(always)]
    pub fn high(self) -> &'a mut REG::W {
        self.variant(CARRIER_OUT_LV::High)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 3 - reg_tx_conti_mode_ch0."]
    #[inline(always)]
    pub fn tx_conti_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_mem_tx_wrap_en_ch0."]
    #[inline(always)]
    pub fn mem_tx_wrap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - reg_idle_out_lv_ch0."]
    #[inline(always)]
    pub fn idle_out_lv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_idle_out_en_ch0."]
    #[inline(always)]
    pub fn idle_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_tx_stop_ch0."]
    #[inline(always)]
    pub fn tx_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:15 - reg_div_cnt_ch0."]
    #[inline(always)]
    pub fn div_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:18 - reg_mem_size_ch0."]
    #[inline(always)]
    pub fn mem_size(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bit 20 - reg_carrier_eff_en_ch0."]
    #[inline(always)]
    pub fn carrier_eff_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - reg_carrier_en_ch0."]
    #[inline(always)]
    pub fn carrier_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - reg_carrier_out_lv_ch0."]
    #[inline(always)]
    pub fn carrier_out_lv(&self) -> crate::BitReader<CARRIER_OUT_LV> {
        <crate::BitReader<CARRIER_OUT_LV>>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - reg_tx_start_ch0."]
    #[inline(always)]
    pub fn tx_start(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - reg_mem_rd_rst_ch0."]
    #[inline(always)]
    pub fn mem_rd_rst(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - reg_apb_mem_rst_ch0."]
    #[inline(always)]
    pub fn apb_mem_rst(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - reg_tx_conti_mode_ch0."]
    #[inline(always)]
    pub fn tx_conti_mode(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - reg_mem_tx_wrap_en_ch0."]
    #[inline(always)]
    pub fn mem_tx_wrap_en(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - reg_idle_out_lv_ch0."]
    #[inline(always)]
    pub fn idle_out_lv(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - reg_idle_out_en_ch0."]
    #[inline(always)]
    pub fn idle_out_en(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - reg_tx_stop_ch0."]
    #[inline(always)]
    pub fn tx_stop(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:15 - reg_div_cnt_ch0."]
    #[inline(always)]
    pub fn div_cnt(&mut self) -> crate::FieldWriter<'_, CH_TX_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, CH_TX_CONF0_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:18 - reg_mem_size_ch0."]
    #[inline(always)]
    pub fn mem_size(&mut self) -> crate::FieldWriter<'_, CH_TX_CONF0_SPEC, 3> {
        <crate::FieldWriter<'_, CH_TX_CONF0_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bit 20 - reg_carrier_eff_en_ch0."]
    #[inline(always)]
    pub fn carrier_eff_en(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - reg_carrier_en_ch0."]
    #[inline(always)]
    pub fn carrier_en(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - reg_carrier_out_lv_ch0."]
    #[inline(always)]
    pub fn carrier_out_lv(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC, CARRIER_OUT_LV> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC, CARRIER_OUT_LV>>::new(self, 22)
    }
    #[doc = "Bit 23 - reg_afifo_rst_ch0."]
    #[inline(always)]
    pub fn afifo_rst(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - reg_reg_conf_update_ch0."]
    #[inline(always)]
    pub fn conf_update(&mut self) -> crate::BitWriter<'_, CH_TX_CONF0_SPEC> {
        <crate::BitWriter<'_, CH_TX_CONF0_SPEC>>::new(self, 24)
    }
}
#[doc = "`CH%s_TX_CONF0` register"]
pub struct CH_TX_CONF0_SPEC;
unsafe impl crate::RegisterSpec for CH_TX_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0071_0200;
}
