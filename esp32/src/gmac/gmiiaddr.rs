#[doc = "Register `GMIIADDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GMIIADDR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "When set this bit indicates to the PHY that this is a Write operation using the MII Data register. If this bit is not set it indicates that this is a Read operation that is placing the data in the MII Data register.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MIIWRITE {
    #[doc = "0: PHY read operation."]
    Read  = 0,
    #[doc = "1: PHY write operation."]
    Write = 1,
}
impl From<MIIWRITE> for bool {
    #[inline(always)]
    fn from(variant: MIIWRITE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MIIWRITE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MIIWRITE {
        match self.bits {
            false => MIIWRITE::Read,
            true => MIIWRITE::Write,
        }
    }
    #[doc = "PHY read operation."]
    #[inline(always)]
    pub fn is_read(&self) -> bool {
        *self == MIIWRITE::Read
    }
    #[doc = "PHY write operation."]
    #[inline(always)]
    pub fn is_write(&self) -> bool {
        *self == MIIWRITE::Write
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MIIWRITE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "PHY read operation."]
    #[inline(always)]
    pub fn read(self) -> &'a mut REG::W {
        self.variant(MIIWRITE::Read)
    }
    #[doc = "PHY write operation."]
    #[inline(always)]
    pub fn write(self) -> &'a mut REG::W {
        self.variant(MIIWRITE::Write)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - This bit should read logic 0 before writing to PHY Addr Register and PHY data Register.During a PHY register access the software sets this bit to 1'b1 to indicate that a Read or Write access is in progress. PHY data Register is invalid until this bit is cleared by the MAC. Therefore PHY data Register (MII Data) should be kept valid until the MAC clears this bit during a PHY Write operation. Similarly for a read operation the contents of Register 5 are not valid until this bit is cleared. The subsequent read or write operation should happen only after the previous operation is complete. Because there is no acknowledgment from the PHY to MAC after a read or write operation is completed there is no change in the functionality of this bit even when the PHY is not Present."]
    #[inline(always)]
    pub fn miibusy(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - When set this bit indicates to the PHY that this is a Write operation using the MII Data register. If this bit is not set it indicates that this is a Read operation that is placing the data in the MII Data register."]
    #[inline(always)]
    pub fn miiwrite(&self) -> crate::BitReader<MIIWRITE> {
        <crate::BitReader<MIIWRITE>>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:5 - CSR clock range: 1.0 MHz ~ 2.5 MHz. 4'b0000: When the APB clock frequency is 80 MHz the MDC clock frequency is APB CLK/42 4'b0011: When the APB clock frequency is 40 MHz the MDC clock frequency is APB CLK/26."]
    #[inline(always)]
    pub fn miicsrclk(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 0x0f) as u8)
    }
    #[doc = "Bits 6:10 - These bits select the desired MII register in the selected PHY device."]
    #[inline(always)]
    pub fn miireg(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x1f) as u8)
    }
    #[doc = "Bits 11:15 - This field indicates which of the 32 possible PHY devices are being accessed."]
    #[inline(always)]
    pub fn miidev(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This bit should read logic 0 before writing to PHY Addr Register and PHY data Register.During a PHY register access the software sets this bit to 1'b1 to indicate that a Read or Write access is in progress. PHY data Register is invalid until this bit is cleared by the MAC. Therefore PHY data Register (MII Data) should be kept valid until the MAC clears this bit during a PHY Write operation. Similarly for a read operation the contents of Register 5 are not valid until this bit is cleared. The subsequent read or write operation should happen only after the previous operation is complete. Because there is no acknowledgment from the PHY to MAC after a read or write operation is completed there is no change in the functionality of this bit even when the PHY is not Present."]
    #[inline(always)]
    pub fn miibusy(&mut self) -> crate::BitWriter<'_, GMIIADDR_SPEC> {
        <crate::BitWriter<'_, GMIIADDR_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - When set this bit indicates to the PHY that this is a Write operation using the MII Data register. If this bit is not set it indicates that this is a Read operation that is placing the data in the MII Data register."]
    #[inline(always)]
    pub fn miiwrite(&mut self) -> crate::BitWriter<'_, GMIIADDR_SPEC, MIIWRITE> {
        <crate::BitWriter<'_, GMIIADDR_SPEC, MIIWRITE>>::new(self, 1)
    }
    #[doc = "Bits 2:5 - CSR clock range: 1.0 MHz ~ 2.5 MHz. 4'b0000: When the APB clock frequency is 80 MHz the MDC clock frequency is APB CLK/42 4'b0011: When the APB clock frequency is 40 MHz the MDC clock frequency is APB CLK/26."]
    #[inline(always)]
    pub fn miicsrclk(&mut self) -> crate::FieldWriter<'_, GMIIADDR_SPEC, 4> {
        <crate::FieldWriter<'_, GMIIADDR_SPEC, 4>>::new(self, 2)
    }
    #[doc = "Bits 6:10 - These bits select the desired MII register in the selected PHY device."]
    #[inline(always)]
    pub fn miireg(&mut self) -> crate::FieldWriter<'_, GMIIADDR_SPEC, 5> {
        <crate::FieldWriter<'_, GMIIADDR_SPEC, 5>>::new(self, 6)
    }
    #[doc = "Bits 11:15 - This field indicates which of the 32 possible PHY devices are being accessed."]
    #[inline(always)]
    pub fn miidev(&mut self) -> crate::FieldWriter<'_, GMIIADDR_SPEC, 5> {
        <crate::FieldWriter<'_, GMIIADDR_SPEC, 5>>::new(self, 11)
    }
}
#[doc = "`GMIIADDR` register"]
pub struct GMIIADDR_SPEC;
unsafe impl crate::RegisterSpec for GMIIADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
