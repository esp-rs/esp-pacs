#[doc = "Register `CTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "reg_sda_force_out\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SDA_FORCE_OUT {
    #[doc = "0: Open-drain output."]
    OpenDrain    = 0,
    #[doc = "1: Direct output."]
    DirectOutput = 1,
}
impl From<SDA_FORCE_OUT> for bool {
    #[inline(always)]
    fn from(variant: SDA_FORCE_OUT) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SDA_FORCE_OUT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SDA_FORCE_OUT {
        match self.bits {
            false => SDA_FORCE_OUT::OpenDrain,
            true => SDA_FORCE_OUT::DirectOutput,
        }
    }
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn is_open_drain(&self) -> bool {
        *self == SDA_FORCE_OUT::OpenDrain
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn is_direct_output(&self) -> bool {
        *self == SDA_FORCE_OUT::DirectOutput
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SDA_FORCE_OUT>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn open_drain(self) -> &'a mut REG::W {
        self.variant(SDA_FORCE_OUT::OpenDrain)
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn direct_output(self) -> &'a mut REG::W {
        self.variant(SDA_FORCE_OUT::DirectOutput)
    }
}
#[doc = "reg_scl_force_out\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SCL_FORCE_OUT {
    #[doc = "0: Open-drain output."]
    OpenDrain    = 0,
    #[doc = "1: Direct output."]
    DirectOutput = 1,
}
impl From<SCL_FORCE_OUT> for bool {
    #[inline(always)]
    fn from(variant: SCL_FORCE_OUT) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SCL_FORCE_OUT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SCL_FORCE_OUT {
        match self.bits {
            false => SCL_FORCE_OUT::OpenDrain,
            true => SCL_FORCE_OUT::DirectOutput,
        }
    }
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn is_open_drain(&self) -> bool {
        *self == SCL_FORCE_OUT::OpenDrain
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn is_direct_output(&self) -> bool {
        *self == SCL_FORCE_OUT::DirectOutput
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SCL_FORCE_OUT>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn open_drain(self) -> &'a mut REG::W {
        self.variant(SCL_FORCE_OUT::OpenDrain)
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn direct_output(self) -> &'a mut REG::W {
        self.variant(SCL_FORCE_OUT::DirectOutput)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - reg_sda_force_out"]
    #[inline(always)]
    pub fn sda_force_out(&self) -> crate::BitReader<SDA_FORCE_OUT> {
        <crate::BitReader<SDA_FORCE_OUT>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - reg_scl_force_out"]
    #[inline(always)]
    pub fn scl_force_out(&self) -> crate::BitReader<SCL_FORCE_OUT> {
        <crate::BitReader<SCL_FORCE_OUT>>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - reg_sample_scl_level"]
    #[inline(always)]
    pub fn sample_scl_level(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - reg_rx_full_ack_level"]
    #[inline(always)]
    pub fn rx_full_ack_level(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - reg_ms_mode"]
    #[inline(always)]
    pub fn ms_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - reg_tx_lsb_first"]
    #[inline(always)]
    pub fn tx_lsb_first(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - reg_rx_lsb_first"]
    #[inline(always)]
    pub fn rx_lsb_first(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - reg_clk_en"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - reg_arbitration_en"]
    #[inline(always)]
    pub fn arbitration_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - reg_slv_tx_auto_start_en"]
    #[inline(always)]
    pub fn slv_tx_auto_start_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - reg_addr_10bit_rw_check_en"]
    #[inline(always)]
    pub fn addr_10bit_rw_check_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - reg_addr_broadcasting_en"]
    #[inline(always)]
    pub fn addr_broadcasting_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - reg_sda_force_out"]
    #[inline(always)]
    pub fn sda_force_out(&mut self) -> crate::BitWriter<'_, CTR_SPEC, SDA_FORCE_OUT> {
        <crate::BitWriter<'_, CTR_SPEC, SDA_FORCE_OUT>>::new(self, 0)
    }
    #[doc = "Bit 1 - reg_scl_force_out"]
    #[inline(always)]
    pub fn scl_force_out(&mut self) -> crate::BitWriter<'_, CTR_SPEC, SCL_FORCE_OUT> {
        <crate::BitWriter<'_, CTR_SPEC, SCL_FORCE_OUT>>::new(self, 1)
    }
    #[doc = "Bit 2 - reg_sample_scl_level"]
    #[inline(always)]
    pub fn sample_scl_level(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - reg_rx_full_ack_level"]
    #[inline(always)]
    pub fn rx_full_ack_level(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - reg_ms_mode"]
    #[inline(always)]
    pub fn ms_mode(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - reg_trans_start"]
    #[inline(always)]
    pub fn trans_start(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - reg_tx_lsb_first"]
    #[inline(always)]
    pub fn tx_lsb_first(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - reg_rx_lsb_first"]
    #[inline(always)]
    pub fn rx_lsb_first(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - reg_clk_en"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - reg_arbitration_en"]
    #[inline(always)]
    pub fn arbitration_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - reg_fsm_rst"]
    #[inline(always)]
    pub fn fsm_rst(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - reg_conf_upgate"]
    #[inline(always)]
    pub fn conf_upgate(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - reg_slv_tx_auto_start_en"]
    #[inline(always)]
    pub fn slv_tx_auto_start_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - reg_addr_10bit_rw_check_en"]
    #[inline(always)]
    pub fn addr_10bit_rw_check_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - reg_addr_broadcasting_en"]
    #[inline(always)]
    pub fn addr_broadcasting_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 14)
    }
}
#[doc = "`CTR` register"]
pub struct CTR_SPEC;
unsafe impl crate::RegisterSpec for CTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x020b;
}
