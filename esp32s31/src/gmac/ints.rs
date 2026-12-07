#[doc = "Register `INTS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - RGMII or SMII Interrupt Status This bit is set because of any change in value of the Link Status of RGMII or SMII interface _Bit 3 in Register 54 _SGMII/RGMII/SMII Control and Status Register__ This bit is cleared when you perform a read operation on the SGMII/RGMII/SMII Control and Status Register This bit is valid only when you select the optional RGMII or SMII PHY interface during core configuration and operation"]
    #[inline(always)]
    pub fn rgsmiiis(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - PCS Link Status Changed This bit is set because of any change in Link Status in the TBI, RTBI, or SGMII PHY interface _Bit 2 in Register 49 _AN Status Register__ This bit is cleared when you perform a read operation on the AN Status register This bit is valid only when you select the optional TBI, RTBI, or SGMII PHY interface during core configuration and operation"]
    #[inline(always)]
    pub fn pcslchgis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - PCS AutoNegotiation Complete This bit is set when the Autonegotiation is completed in the TBI, RTBI, or SGMII PHY interface _Bit 5 in Register 49 _AN Status Register__ This bit is cleared when you perform a read operation to the AN Status register This bit is valid only when you select the optional TBI, RTBI, or SGMII PHY interface during core configuration and operation"]
    #[inline(always)]
    pub fn pcsancis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - PMT Interrupt Status This bit is set when a magic packet or remote wakeup frame is received in the powerdown mode _see Bits 5 and 6 in the PMT Control and Status Register_ This bit is cleared when both Bits\\[6:5\\] are cleared because of a read operation to the PMT Control and Status register This bit is valid only when you select the optional PMT module during core configuration"]
    #[inline(always)]
    pub fn pmtis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - MMC Interrupt Status This bit is set high when any of the Bits \\[7:5\\] is set high and cleared only when all of these bits are low This bit is valid only when you select the optional MMC module during core configuration"]
    #[inline(always)]
    pub fn mmcis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - MMC Receive Interrupt Status This bit is set high when an interrupt is generated in the MMC Receive Interrupt Register This bit is cleared when all the bits in this interrupt register are cleared This bit is valid only when you select the optional MMC module during core configuration"]
    #[inline(always)]
    pub fn mmcrxis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - MMC Transmit Interrupt Status This bit is set high when an interrupt is generated in the MMC Transmit Interrupt Register This bit is cleared when all the bits in this interrupt register are cleared This bit is valid only when you select the optional MMC module during core configuration"]
    #[inline(always)]
    pub fn mmctxis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - MMC Receive Checksum Offload Interrupt Status This bit is set high when an interrupt is generated in the MMC Receive Checksum Offload Interrupt Register This bit is cleared when all the bits in this interrupt register are cleared This bit is valid only when you select the optional MMC module and Checksum Offload Engine _Type 2_ during core configuration"]
    #[inline(always)]
    pub fn mmcrxipis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 9 - Timestamp Interrupt Status When the Advanced Timestamp feature is enabled, this bit is set when R_SS_RC any of the following conditions is true: The system time value equals or exceeds the value specified in the Target Time High and Low registers There is an overflow in the seconds register The Auxiliary snapshot trigger is asserted This bit is cleared on reading Bit 0 of Register 458 _Timestamp Status Register_ If default Timestamping is enabled, when set, this bit indicates that the system time value is equal to or exceeds the value specified in the Target Time registers In this mode, this bit is cleared after the completion of the read of this bit In all other modes, this bit is reserved"]
    #[inline(always)]
    pub fn tsis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - LPI Interrupt Status When the Energy Efficient Ethernet feature is enabled, this bit is set for any LPI state entry or exit in the MAC Transmitter or Receiver This bit is cleared on reading Bit 0 of Register 12 _LPI Control and Status Register_ In all other modes, this bit is reserved"]
    #[inline(always)]
    pub fn lpiis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - GPI Interrupt Status When the GPIO feature is enabled, this bit is set when any active event _LL or LH_ occurs on the GPIS field _Bits \\[3:0\\]_ of Register 56 _General Purpose IO Register_ and the corresponding GPIE bit is enabled This bit is cleared on reading lane 0 _GPIS_ of Register 56 _General Purpose IO Register_ When the GPIO feature is not enabled, this bit is reserved"]
    #[inline(always)]
    pub fn gpiis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
#[doc = "`INTS` register"]
pub struct INTS_SPEC;
unsafe impl crate::RegisterSpec for INTS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
