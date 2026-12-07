#[doc = "Register `INTMASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTMASK` writer"]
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
    #[doc = "Bit 0 - RGMII or SMII Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of the RGMII or SMII Interrupt Status bit in Register 14 _Interrupt Status Register_"]
    #[inline(always)]
    pub fn rgsmiiim(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - PCS Link Status Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of the PCS Linkstatus changed bit in Register 14 _Interrupt Status Register_"]
    #[inline(always)]
    pub fn pcslchgim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - PCS AN Completion Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of PCS Autonegotiation complete bit in Register 14 _Interrupt Status Register_"]
    #[inline(always)]
    pub fn pcsancim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - PMT Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of PMT Interrupt Status bit in Register 14 _Interrupt Status Register_"]
    #[inline(always)]
    pub fn pmtintmask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 9 - Timestamp Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of Timestamp Interrupt Status bit in Register 14 _Interrupt Status Register_ This bit is valid only when IEEE1588 timestamping is enabled In all other modes, this bit is reserved"]
    #[inline(always)]
    pub fn tsim(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - LPI Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of the LPI Interrupt Status bit in Register 14 _Interrupt Status Register_ This bit is valid only when you select the Energy Efficient Ethernet feature during core configuration In all other modes, this bit is reserved"]
    #[inline(always)]
    pub fn lpiintmask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - RGMII or SMII Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of the RGMII or SMII Interrupt Status bit in Register 14 _Interrupt Status Register_"]
    #[inline(always)]
    pub fn rgsmiiim(&mut self) -> crate::BitWriter<'_, INTMASK_SPEC> {
        <crate::BitWriter<'_, INTMASK_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - PCS Link Status Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of the PCS Linkstatus changed bit in Register 14 _Interrupt Status Register_"]
    #[inline(always)]
    pub fn pcslchgim(&mut self) -> crate::BitWriter<'_, INTMASK_SPEC> {
        <crate::BitWriter<'_, INTMASK_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - PCS AN Completion Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of PCS Autonegotiation complete bit in Register 14 _Interrupt Status Register_"]
    #[inline(always)]
    pub fn pcsancim(&mut self) -> crate::BitWriter<'_, INTMASK_SPEC> {
        <crate::BitWriter<'_, INTMASK_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - PMT Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of PMT Interrupt Status bit in Register 14 _Interrupt Status Register_"]
    #[inline(always)]
    pub fn pmtintmask(&mut self) -> crate::BitWriter<'_, INTMASK_SPEC> {
        <crate::BitWriter<'_, INTMASK_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 9 - Timestamp Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of Timestamp Interrupt Status bit in Register 14 _Interrupt Status Register_ This bit is valid only when IEEE1588 timestamping is enabled In all other modes, this bit is reserved"]
    #[inline(always)]
    pub fn tsim(&mut self) -> crate::BitWriter<'_, INTMASK_SPEC> {
        <crate::BitWriter<'_, INTMASK_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - LPI Interrupt Mask When set, this bit disables the assertion of the interrupt signal because of the setting of the LPI Interrupt Status bit in Register 14 _Interrupt Status Register_ This bit is valid only when you select the Energy Efficient Ethernet feature during core configuration In all other modes, this bit is reserved"]
    #[inline(always)]
    pub fn lpiintmask(&mut self) -> crate::BitWriter<'_, INTMASK_SPEC> {
        <crate::BitWriter<'_, INTMASK_SPEC>>::new(self, 10)
    }
}
#[doc = "`INTMASK` register"]
pub struct INTMASK_SPEC;
unsafe impl crate::RegisterSpec for INTMASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
