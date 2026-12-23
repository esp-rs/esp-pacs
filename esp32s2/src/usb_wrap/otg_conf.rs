#[doc = "Register `OTG_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OTG_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Select internal external PHY. 1'b0: Select internal PHY. 1'b1: Select external PHY.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PHY_SEL {
    #[doc = "0: Select internal PHY."]
    Internal = 0,
    #[doc = "1: Select external PHY."]
    External = 1,
}
impl From<PHY_SEL> for bool {
    #[inline(always)]
    fn from(variant: PHY_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<PHY_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> PHY_SEL {
        match self.bits {
            false => PHY_SEL::Internal,
            true => PHY_SEL::External,
        }
    }
    #[doc = "Select internal PHY."]
    #[inline(always)]
    pub fn is_internal(&self) -> bool {
        *self == PHY_SEL::Internal
    }
    #[doc = "Select external PHY."]
    #[inline(always)]
    pub fn is_external(&self) -> bool {
        *self == PHY_SEL::External
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, PHY_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Select internal PHY."]
    #[inline(always)]
    pub fn internal(self) -> &'a mut REG::W {
        self.variant(PHY_SEL::Internal)
    }
    #[doc = "Select external PHY."]
    #[inline(always)]
    pub fn external(self) -> &'a mut REG::W {
        self.variant(PHY_SEL::External)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - This bit is used to enable the software over-ride of srp session end signal. 1'b0: the signal is controlled by the chip input. 1'b1: the signal is controlled by the software."]
    #[inline(always)]
    pub fn srp_sessend_override(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Software over-ride value of srp session end signal."]
    #[inline(always)]
    pub fn srp_sessend_value(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Select internal external PHY. 1'b0: Select internal PHY. 1'b1: Select external PHY."]
    #[inline(always)]
    pub fn phy_sel(&self) -> crate::BitReader<PHY_SEL> {
        <crate::BitReader<PHY_SEL>>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Force the dfifo to go into low power mode. The data in dfifo will not lost."]
    #[inline(always)]
    pub fn dfifo_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Bypass Debounce filters for avalid,bvalid,vbusvalid,session end, id signals"]
    #[inline(always)]
    pub fn dbnce_fltr_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Enable software controlle USB D+ D- exchange"]
    #[inline(always)]
    pub fn exchg_pins_override(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - USB D+ D- exchange. 1'b0: don't change. 1'b1: exchange D+ D-"]
    #[inline(always)]
    pub fn exchg_pins(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:8 - Control single-end input high threshold,1.76V to 2V, step 80mV"]
    #[inline(always)]
    pub fn vrefh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 9:10 - Control single-end input low threshold,0.8V to 1.04V, step 80mV"]
    #[inline(always)]
    pub fn vrefl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
    #[doc = "Bit 11 - Enable software controlle input threshold"]
    #[inline(always)]
    pub fn vref_override(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Enable software controlle USB D+ D- pullup pulldown"]
    #[inline(always)]
    pub fn pad_pull_override(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Controlle USB D+ pullup"]
    #[inline(always)]
    pub fn dp_pullup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Controlle USB D+ pulldown"]
    #[inline(always)]
    pub fn dp_pulldown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Controlle USB D+ pullup"]
    #[inline(always)]
    pub fn dm_pullup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Controlle USB D+ pulldown"]
    #[inline(always)]
    pub fn dm_pulldown(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Controlle pullup value. 1'b0: typical value is 2.4K. 1'b1: typical value is 1.2K."]
    #[inline(always)]
    pub fn pullup_value(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Enable USB pad function"]
    #[inline(always)]
    pub fn usb_pad_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Force ahb clock always on"]
    #[inline(always)]
    pub fn ahb_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Force phy clock always on"]
    #[inline(always)]
    pub fn phy_clk_force_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Select phy tx signal output clock edge. 1'b0: negedge. 1'b1: posedge."]
    #[inline(always)]
    pub fn phy_tx_edge_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Disable the dfifo to go into low power mode. The data in dfifo will not lost."]
    #[inline(always)]
    pub fn dfifo_force_pu(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 31 - Disable auto clock gating of CSR registers"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - This bit is used to enable the software over-ride of srp session end signal. 1'b0: the signal is controlled by the chip input. 1'b1: the signal is controlled by the software."]
    #[inline(always)]
    pub fn srp_sessend_override(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Software over-ride value of srp session end signal."]
    #[inline(always)]
    pub fn srp_sessend_value(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Select internal external PHY. 1'b0: Select internal PHY. 1'b1: Select external PHY."]
    #[inline(always)]
    pub fn phy_sel(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC, PHY_SEL> {
        <crate::BitWriter<'_, OTG_CONF_SPEC, PHY_SEL>>::new(self, 2)
    }
    #[doc = "Bit 3 - Force the dfifo to go into low power mode. The data in dfifo will not lost."]
    #[inline(always)]
    pub fn dfifo_force_pd(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Bypass Debounce filters for avalid,bvalid,vbusvalid,session end, id signals"]
    #[inline(always)]
    pub fn dbnce_fltr_bypass(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Enable software controlle USB D+ D- exchange"]
    #[inline(always)]
    pub fn exchg_pins_override(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - USB D+ D- exchange. 1'b0: don't change. 1'b1: exchange D+ D-"]
    #[inline(always)]
    pub fn exchg_pins(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:8 - Control single-end input high threshold,1.76V to 2V, step 80mV"]
    #[inline(always)]
    pub fn vrefh(&mut self) -> crate::FieldWriter<'_, OTG_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, OTG_CONF_SPEC, 2>>::new(self, 7)
    }
    #[doc = "Bits 9:10 - Control single-end input low threshold,0.8V to 1.04V, step 80mV"]
    #[inline(always)]
    pub fn vrefl(&mut self) -> crate::FieldWriter<'_, OTG_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, OTG_CONF_SPEC, 2>>::new(self, 9)
    }
    #[doc = "Bit 11 - Enable software controlle input threshold"]
    #[inline(always)]
    pub fn vref_override(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Enable software controlle USB D+ D- pullup pulldown"]
    #[inline(always)]
    pub fn pad_pull_override(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - Controlle USB D+ pullup"]
    #[inline(always)]
    pub fn dp_pullup(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14 - Controlle USB D+ pulldown"]
    #[inline(always)]
    pub fn dp_pulldown(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15 - Controlle USB D+ pullup"]
    #[inline(always)]
    pub fn dm_pullup(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16 - Controlle USB D+ pulldown"]
    #[inline(always)]
    pub fn dm_pulldown(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - Controlle pullup value. 1'b0: typical value is 2.4K. 1'b1: typical value is 1.2K."]
    #[inline(always)]
    pub fn pullup_value(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - Enable USB pad function"]
    #[inline(always)]
    pub fn usb_pad_enable(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - Force ahb clock always on"]
    #[inline(always)]
    pub fn ahb_clk_force_on(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 19)
    }
    #[doc = "Bit 20 - Force phy clock always on"]
    #[inline(always)]
    pub fn phy_clk_force_on(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21 - Select phy tx signal output clock edge. 1'b0: negedge. 1'b1: posedge."]
    #[inline(always)]
    pub fn phy_tx_edge_sel(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22 - Disable the dfifo to go into low power mode. The data in dfifo will not lost."]
    #[inline(always)]
    pub fn dfifo_force_pu(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 31 - Disable auto clock gating of CSR registers"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, OTG_CONF_SPEC> {
        <crate::BitWriter<'_, OTG_CONF_SPEC>>::new(self, 31)
    }
}
#[doc = "`OTG_CONF` register"]
pub struct OTG_CONF_SPEC;
unsafe impl crate::RegisterSpec for OTG_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x001c_0000;
}
