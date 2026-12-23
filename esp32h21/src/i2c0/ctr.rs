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
#[doc = "Configures the SDA output mode.\\\\ 0: Open drain output \\\\ 1: Direct output \\\\\n\nValue on reset: 0"]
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
#[doc = "Configures the SCL output mode.\\\\ 0: Open drain output \\\\ 1: Direct output \\\\\n\nValue on reset: 0"]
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
#[doc = "Configures the module as an I2C Master or Slave.\\\\ 0: Slave \\\\ 1: Master \\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MS_MODE {
    #[doc = "0: Slave mode."]
    Slave  = 0,
    #[doc = "1: Master mode."]
    Master = 1,
}
impl From<MS_MODE> for bool {
    #[inline(always)]
    fn from(variant: MS_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MS_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MS_MODE {
        match self.bits {
            false => MS_MODE::Slave,
            true => MS_MODE::Master,
        }
    }
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn is_slave(&self) -> bool {
        *self == MS_MODE::Slave
    }
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn is_master(&self) -> bool {
        *self == MS_MODE::Master
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MS_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Slave mode."]
    #[inline(always)]
    pub fn slave(self) -> &'a mut REG::W {
        self.variant(MS_MODE::Slave)
    }
    #[doc = "Master mode."]
    #[inline(always)]
    pub fn master(self) -> &'a mut REG::W {
        self.variant(MS_MODE::Master)
    }
}
#[doc = "Configures whether or not to control the sending order for data needing to be sent.\\\\ 0: Send data from the most significant bit \\\\ 1: Send data from the least significant bit \\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BIT_ORDER {
    #[doc = "0: Most significant bit first."]
    MsbFirst = 0,
    #[doc = "1: Least significant bit first."]
    LsbFirst = 1,
}
impl From<BIT_ORDER> for bool {
    #[inline(always)]
    fn from(variant: BIT_ORDER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<BIT_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BIT_ORDER {
        match self.bits {
            false => BIT_ORDER::MsbFirst,
            true => BIT_ORDER::LsbFirst,
        }
    }
    #[doc = "Most significant bit first."]
    #[inline(always)]
    pub fn is_msb_first(&self) -> bool {
        *self == BIT_ORDER::MsbFirst
    }
    #[doc = "Least significant bit first."]
    #[inline(always)]
    pub fn is_lsb_first(&self) -> bool {
        *self == BIT_ORDER::LsbFirst
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, BIT_ORDER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Most significant bit first."]
    #[inline(always)]
    pub fn msb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::MsbFirst)
    }
    #[doc = "Least significant bit first."]
    #[inline(always)]
    pub fn lsb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::LsbFirst)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures the SDA output mode.\\\\ 0: Open drain output \\\\ 1: Direct output \\\\"]
    #[inline(always)]
    pub fn sda_force_out(&self) -> crate::BitReader<SDA_FORCE_OUT> {
        <crate::BitReader<SDA_FORCE_OUT>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures the SCL output mode.\\\\ 0: Open drain output \\\\ 1: Direct output \\\\"]
    #[inline(always)]
    pub fn scl_force_out(&self) -> crate::BitReader<SCL_FORCE_OUT> {
        <crate::BitReader<SCL_FORCE_OUT>>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures the sample mode for SDA.\\\\ 0: Sample SDA data on the SCL high level \\\\ 1: Sample SDA data on the SCL low level \\\\"]
    #[inline(always)]
    pub fn sample_scl_level(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures the ACK value that needs to be sent by master when rx_fifo_cnt has reached the threshold.\\\\"]
    #[inline(always)]
    pub fn rx_full_ack_level(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures the module as an I2C Master or Slave.\\\\ 0: Slave \\\\ 1: Master \\\\"]
    #[inline(always)]
    pub fn ms_mode(&self) -> crate::BitReader<MS_MODE> {
        <crate::BitReader<MS_MODE>>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to control the sending order for data needing to be sent.\\\\ 0: Send data from the most significant bit \\\\ 1: Send data from the least significant bit \\\\"]
    #[inline(always)]
    pub fn tx_lsb_first(&self) -> crate::BitReader<BIT_ORDER> {
        <crate::BitReader<BIT_ORDER>>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures whether or not to control the storage order for received data.\\\\ 0: Receive data from the most significant bit \\\\ 1: Receive data from the least significant bit \\\\"]
    #[inline(always)]
    pub fn rx_lsb_first(&self) -> crate::BitReader<BIT_ORDER> {
        <crate::BitReader<BIT_ORDER>>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether to gate clock signal for registers.\\\\ 0: Support clock only when registers are read or written to by software \\\\ 1: Force clock on for registers \\\\"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Configures whether to enable I2C bus arbitration detection.\\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn arbitration_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 12 - Configures whether to enable slave to send data automatically\\\\ 0: Disable\\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn slv_tx_auto_start_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Configures whether to check if the 13/\\overline W$ bit of 10-bit addressing consists with I2C protocol.\\\\ 0: Not check\\\\ 1: Check"]
    #[inline(always)]
    pub fn addr_10bit_rw_check_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Configures whether to support the 7-bit general call function.\\\\ 0: Not support \\\\ 1: Support \\\\"]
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
    #[doc = "Bit 0 - Configures the SDA output mode.\\\\ 0: Open drain output \\\\ 1: Direct output \\\\"]
    #[inline(always)]
    pub fn sda_force_out(&mut self) -> crate::BitWriter<'_, CTR_SPEC, SDA_FORCE_OUT> {
        <crate::BitWriter<'_, CTR_SPEC, SDA_FORCE_OUT>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures the SCL output mode.\\\\ 0: Open drain output \\\\ 1: Direct output \\\\"]
    #[inline(always)]
    pub fn scl_force_out(&mut self) -> crate::BitWriter<'_, CTR_SPEC, SCL_FORCE_OUT> {
        <crate::BitWriter<'_, CTR_SPEC, SCL_FORCE_OUT>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures the sample mode for SDA.\\\\ 0: Sample SDA data on the SCL high level \\\\ 1: Sample SDA data on the SCL low level \\\\"]
    #[inline(always)]
    pub fn sample_scl_level(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures the ACK value that needs to be sent by master when rx_fifo_cnt has reached the threshold.\\\\"]
    #[inline(always)]
    pub fn rx_full_ack_level(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures the module as an I2C Master or Slave.\\\\ 0: Slave \\\\ 1: Master \\\\"]
    #[inline(always)]
    pub fn ms_mode(&mut self) -> crate::BitWriter<'_, CTR_SPEC, MS_MODE> {
        <crate::BitWriter<'_, CTR_SPEC, MS_MODE>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether the slave starts sending the data in TX FIFO.\\\\ 0: No effect \\\\ 1: Start"]
    #[inline(always)]
    pub fn trans_start(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Configures whether or not to control the sending order for data needing to be sent.\\\\ 0: Send data from the most significant bit \\\\ 1: Send data from the least significant bit \\\\"]
    #[inline(always)]
    pub fn tx_lsb_first(&mut self) -> crate::BitWriter<'_, CTR_SPEC, BIT_ORDER> {
        <crate::BitWriter<'_, CTR_SPEC, BIT_ORDER>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures whether or not to control the storage order for received data.\\\\ 0: Receive data from the most significant bit \\\\ 1: Receive data from the least significant bit \\\\"]
    #[inline(always)]
    pub fn rx_lsb_first(&mut self) -> crate::BitWriter<'_, CTR_SPEC, BIT_ORDER> {
        <crate::BitWriter<'_, CTR_SPEC, BIT_ORDER>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether to gate clock signal for registers.\\\\ 0: Support clock only when registers are read or written to by software \\\\ 1: Force clock on for registers \\\\"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Configures whether to enable I2C bus arbitration detection.\\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn arbitration_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Configures whether to reset the SCL_FSM.\\\\ 0: No effect \\\\ 1: Reset"]
    #[inline(always)]
    pub fn fsm_rst(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Configures the bit for synchronization.\\\\ 0: No effect \\\\ 1: Synchronize"]
    #[inline(always)]
    pub fn conf_upgate(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Configures whether to enable slave to send data automatically\\\\ 0: Disable\\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn slv_tx_auto_start_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Configures whether to check if the 13/\\overline W$ bit of 10-bit addressing consists with I2C protocol.\\\\ 0: Not check\\\\ 1: Check"]
    #[inline(always)]
    pub fn addr_10bit_rw_check_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Configures whether to support the 7-bit general call function.\\\\ 0: Not support \\\\ 1: Support \\\\"]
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
}
