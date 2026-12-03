#[doc = "Register `GPVNDCTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GPVNDCTL` writer"]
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
    #[doc = "Bits 0:7 - Register Data (RegData) Contains the write data for register write. Read data for register read, valid when VStatus Done is set."]
    #[inline(always)]
    pub fn regdata(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - UTMI+ Vendor Control Register Address (VCtrl) The 4-bit register address a vendor defined 4-bit parallel output bus. Bits 11:8 of this field are placed on utmi_vcontrol\\[3:0\\]. ULPI Extended Register Address (ExtRegAddr) The 6-bit PHY extended register address."]
    #[inline(always)]
    pub fn vctrl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:21 - Register Address (RegAddr) The 6-bit PHY register address for immediate PHY Register set access. Set to 6'h2F for Extended PHY Register set access."]
    #[inline(always)]
    pub fn regaddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 22 - Register Write (RegWr) Set this bit for register writes, and clear it for register reads."]
    #[inline(always)]
    pub fn regwr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 25 - New Register Request (NewRegReq) The application sets this bit for a new vendor control access."]
    #[inline(always)]
    pub fn newregreq(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - VStatus Busy (VStsBsy) The core sets this bit when the vendor control access is in progress and clears this bit when done."]
    #[inline(always)]
    pub fn vstsbsy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - VStatus Done (VStsDone) The core sets this bit when the vendor control access is done. This bit is cleared by the core when the application sets the New Register Request bit (bit 25)."]
    #[inline(always)]
    pub fn vstsdone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 31 - Disable ULPI Drivers (DisUlpiDrvr) The application sets this bit when it has finished processing the ULPI Carkit Interrupt (GINTSTS.ULPICKINT). When set, the controller disables drivers for output signals and masks input signal for the ULPI interface. The controller clears this bit before enabling the ULPI interface."]
    #[inline(always)]
    pub fn disulpidrvr(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - Register Data (RegData) Contains the write data for register write. Read data for register read, valid when VStatus Done is set."]
    #[inline(always)]
    pub fn regdata(&mut self) -> crate::FieldWriter<'_, GPVNDCTL_SPEC, 8> {
        <crate::FieldWriter<'_, GPVNDCTL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - UTMI+ Vendor Control Register Address (VCtrl) The 4-bit register address a vendor defined 4-bit parallel output bus. Bits 11:8 of this field are placed on utmi_vcontrol\\[3:0\\]. ULPI Extended Register Address (ExtRegAddr) The 6-bit PHY extended register address."]
    #[inline(always)]
    pub fn vctrl(&mut self) -> crate::FieldWriter<'_, GPVNDCTL_SPEC, 8> {
        <crate::FieldWriter<'_, GPVNDCTL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:21 - Register Address (RegAddr) The 6-bit PHY register address for immediate PHY Register set access. Set to 6'h2F for Extended PHY Register set access."]
    #[inline(always)]
    pub fn regaddr(&mut self) -> crate::FieldWriter<'_, GPVNDCTL_SPEC, 6> {
        <crate::FieldWriter<'_, GPVNDCTL_SPEC, 6>>::new(self, 16)
    }
    #[doc = "Bit 22 - Register Write (RegWr) Set this bit for register writes, and clear it for register reads."]
    #[inline(always)]
    pub fn regwr(&mut self) -> crate::BitWriter<'_, GPVNDCTL_SPEC> {
        <crate::BitWriter<'_, GPVNDCTL_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 25 - New Register Request (NewRegReq) The application sets this bit for a new vendor control access."]
    #[inline(always)]
    pub fn newregreq(&mut self) -> crate::BitWriter<'_, GPVNDCTL_SPEC> {
        <crate::BitWriter<'_, GPVNDCTL_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 27 - VStatus Done (VStsDone) The core sets this bit when the vendor control access is done. This bit is cleared by the core when the application sets the New Register Request bit (bit 25)."]
    #[inline(always)]
    pub fn vstsdone(&mut self) -> crate::BitWriter<'_, GPVNDCTL_SPEC> {
        <crate::BitWriter<'_, GPVNDCTL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 31 - Disable ULPI Drivers (DisUlpiDrvr) The application sets this bit when it has finished processing the ULPI Carkit Interrupt (GINTSTS.ULPICKINT). When set, the controller disables drivers for output signals and masks input signal for the ULPI interface. The controller clears this bit before enabling the ULPI interface."]
    #[inline(always)]
    pub fn disulpidrvr(&mut self) -> crate::BitWriter<'_, GPVNDCTL_SPEC> {
        <crate::BitWriter<'_, GPVNDCTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`GPVNDCTL` register"]
pub struct GPVNDCTL_SPEC;
unsafe impl crate::RegisterSpec for GPVNDCTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
