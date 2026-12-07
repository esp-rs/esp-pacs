#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - OTG Control and Status Register The OTG Control and Status register controls the behavior and reflects the status of the OTG function of the controller."]
    #[inline(always)]
    pub const fn gotgctl(self) -> GOTGCTL {
        unsafe { <GOTGCTL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - OTG Interrupt Register The application reads this register whenever there is an OTG interrupt and clears the bits in this register to clear the OTG interrupt."]
    #[inline(always)]
    pub const fn gotgint(self) -> GOTGINT {
        unsafe { <GOTGINT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - AHB Configuration Register This register can be used to configure the core after power-on or a change in mode. This register mainly contains AHB system-related configuration parameters. Do not change this register after the initial programming. The application must program this register before starting any transactions on either the AHB or the USB."]
    #[inline(always)]
    pub const fn gahbcfg(self) -> GAHBCFG {
        unsafe { <GAHBCFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - USB Configuration Register This register can be used to configure the core after power-on or a changing to Host mode or Device mode. It contains USB and USB-PHY related configuration parameters. The application must program this register before starting any transactions on either the AHB or the USB. Do not make changes to this register after the initial programming."]
    #[inline(always)]
    pub const fn gusbcfg(self) -> GUSBCFG {
        unsafe { <GUSBCFG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Reset Register The application uses this register to reset various hardware features inside the controller."]
    #[inline(always)]
    pub const fn grstctl(self) -> GRSTCTL {
        unsafe { <GRSTCTL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Interrupt Register This register interrupts the application for system-level events in the current mode (Device mode or Host mode). Some of the bits in this register are valid only in Host mode, while others are valid in Device mode only. This register also indicates the current mode. To clear the interrupt status bits of type R_SS_WC, the application must write 1'b1 into the bit. The FIFO status interrupts are read only; once software reads from or writes to the FIFO while servicing these interrupts, FIFO interrupt conditions are cleared automatically. The application must clear the GINTSTS register at initialization before unmasking the interrupt bit to avoid any interrupts generated prior to initialization. Note: Read the reset value of GINTSTS.CurMod only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
    #[inline(always)]
    pub const fn gintsts(self) -> GINTSTS {
        unsafe { <GINTSTS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Interrupt Mask Register This register works with the Interrupt Register (GINTSTS) to interrupt the application. When an interrupt bit is masked, the interrupt associated with that bit is not generated. However, the GINTSTS register bit corresponding to that interrupt is still set. Note: The fields of this register change depending on host or device mode."]
    #[inline(always)]
    pub const fn gintmsk(self) -> GINTMSK {
        unsafe { <GINTMSK>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Receive Status Debug Read Register A read to the Receive Status Debug Read register returns the contents of the top of the Receive FIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status read when the receive FIFO is empty and returns a value of 32'h0000_0000. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation."]
    #[inline(always)]
    pub const fn grxstsr(self) -> GRXSTSR {
        unsafe { <GRXSTSR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Receive Status Read/Pop Register A read to the Receive Status Read and Pop register returns the contents of the top of the Receive FIFO and additionally pops the top data entry out of the RxFIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status pop/read when the receive FIFO is empty and returns a value of 32'h0000_0000. The application must only pop the Receive Status FIFO when the Receive FIFO Non-Empty bit of the Core Interrupt register (GINTSTS.RxFLvl) is asserted. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation."]
    #[inline(always)]
    pub const fn grxstsp(self) -> GRXSTSP {
        unsafe { <GRXSTSP>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Receive FIFO Size Register The application can program the RAM size that must be allocated to the RxFIFO."]
    #[inline(always)]
    pub const fn grxfsiz(self) -> GRXFSIZ {
        unsafe { <GRXFSIZ>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Non-periodic Transmit FIFO Size Register The application can program the RAM size and the memory start address for the Non-periodic TxFIFO Note: The fields of this register change depending on host or device mode."]
    #[inline(always)]
    pub const fn gnptxfsiz(self) -> GNPTXFSIZ {
        unsafe { <GNPTXFSIZ>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Non-periodic Transmit FIFO/Queue Status Register In Device mode, this register is valid only in Shared FIFO operation. This read-only register contains the free space information for the Non-periodic TxFIFO and the Non-periodic Transmit Request Queue."]
    #[inline(always)]
    pub const fn gnptxsts(self) -> GNPTXSTS {
        unsafe { <GNPTXSTS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x40 - Synopsys ID Register This read-only register contains the release number of the core being used."]
    #[inline(always)]
    pub const fn gsnpsid(self) -> GSNPSID {
        unsafe { <GSNPSID>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - User Hardware Configuration 1 Register This register contains the logical endpoint direction(s) selected using coreConsultant."]
    #[inline(always)]
    pub const fn ghwcfg1(self) -> GHWCFG1 {
        unsafe { <GHWCFG1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - User Hardware Configuration 2 Register This register contains configuration options selected using coreConsultant."]
    #[inline(always)]
    pub const fn ghwcfg2(self) -> GHWCFG2 {
        unsafe { <GHWCFG2>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - User Hardware Configuration 3 Register"]
    #[inline(always)]
    pub const fn ghwcfg3(self) -> GHWCFG3 {
        unsafe { <GHWCFG3>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - User Hardware Configuration 4 Register Note Bit \\[31\\] is available only when Scatter/Gather DMA mode is enabled. When Scatter/Gather DMA mode is disabled, this field is reserved."]
    #[inline(always)]
    pub const fn ghwcfg4(self) -> GHWCFG4 {
        unsafe { <GHWCFG4>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x5c - Global DFIFO Configuration Register"]
    #[inline(always)]
    pub const fn gdfifocfg(self) -> GDFIFOCFG {
        unsafe { <GDFIFOCFG>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x100 - Host Periodic Transmit FIFO Size Register This register holds the size and the memory start address of the Periodic TxFIFO. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
    #[inline(always)]
    pub const fn hptxfsiz(self) -> HPTXFSIZ {
        unsafe { <HPTXFSIZ>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf1(self) -> DIEPTXF1 {
        unsafe { <DIEPTXF1>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf2(self) -> DIEPTXF2 {
        unsafe { <DIEPTXF2>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf3(self) -> DIEPTXF3 {
        unsafe { <DIEPTXF3>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
    #[inline(always)]
    pub const fn dieptxf4(self) -> DIEPTXF4 {
        unsafe { <DIEPTXF4>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x400 - Host Configuration Register"]
    #[inline(always)]
    pub const fn hcfg(self) -> HCFG {
        unsafe { <HCFG>::from_ptr(self.ptr.wrapping_add(1024).cast()) }
    }
    #[doc = "0x404 - Host Frame Interval Register"]
    #[inline(always)]
    pub const fn hfir(self) -> HFIR {
        unsafe { <HFIR>::from_ptr(self.ptr.wrapping_add(1028).cast()) }
    }
    #[doc = "0x408 - Host Frame Number/Frame Time Remaining Register This register indicates the current frame number. It also indicates the time remaining (in terms of the number of PHY clocks) in the current (micro)frame. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only when the PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
    #[inline(always)]
    pub const fn hfnum(self) -> HFNUM {
        unsafe { <HFNUM>::from_ptr(self.ptr.wrapping_add(1032).cast()) }
    }
    #[doc = "0x410 - Host Periodic Transmit FIFO/Queue Status Register"]
    #[inline(always)]
    pub const fn hptxsts(self) -> HPTXSTS {
        unsafe { <HPTXSTS>::from_ptr(self.ptr.wrapping_add(1040).cast()) }
    }
    #[doc = "0x414 - Host All Channels Interrupt Register When a significant event occurs on a channel, the Host All Channels Interrupt register interrupts the application using the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt). This is shown in the Interrupt Hierarchy figure in the databook. There is one interrupt bit per channel, up to a maximum of 16 bits. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Host Channel-n Interrupt register."]
    #[inline(always)]
    pub const fn haint(self) -> HAINT {
        unsafe { <HAINT>::from_ptr(self.ptr.wrapping_add(1044).cast()) }
    }
    #[doc = "0x418 - Host All Channels Interrupt Mask Register The Host All Channel Interrupt Mask register works with the Host All Channel Interrupt register to interrupt the application when an event occurs on a channel. There is one interrupt mask bit per channel, up to a maximum of 16 bits."]
    #[inline(always)]
    pub const fn haintmsk(self) -> HAINTMSK {
        unsafe { <HAINTMSK>::from_ptr(self.ptr.wrapping_add(1048).cast()) }
    }
    #[doc = "0x41c - Host Frame List Base Address Register This register is present only in case of Scatter/Gather DMA. It is implemented as flops. This register holds the starting address of the Frame list information."]
    #[inline(always)]
    pub const fn hflbaddr(self) -> HFLBADDR {
        unsafe { <HFLBADDR>::from_ptr(self.ptr.wrapping_add(1052).cast()) }
    }
    #[doc = "0x440 - Host Port Control and Status Register This register is available only in Host mode. Currently, the OTG Host supports only one port. A single register holds USB port-related information such as USB reset, enable, suspend, resume, connect status, and test mode for each port. It is shown in the Interrupt Hierarchy figure in the databook. The R_SS_WC bits in this register can trigger an interrupt to the application through the Host Port Interrupt bit of the Core Interrupt register (GINTSTS.PrtInt). On a Port Interrupt, the application must read this register and clear the bit that caused the interrupt. For the R_SS_WC bits, the application must write a 1 to the bit to clear the interrupt."]
    #[inline(always)]
    pub const fn hprt(self) -> HPRT {
        unsafe { <HPRT>::from_ptr(self.ptr.wrapping_add(1088).cast()) }
    }
    #[doc = "0x500 - Host Channel 0 Characteristics Register"]
    #[inline(always)]
    pub const fn hcchar0(self) -> HCCHAR0 {
        unsafe { <HCCHAR0>::from_ptr(self.ptr.wrapping_add(1280).cast()) }
    }
    #[doc = "0x508 - Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint0(self) -> HCINT0 {
        unsafe { <HCINT0>::from_ptr(self.ptr.wrapping_add(1288).cast()) }
    }
    #[doc = "0x50c - Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk0(self) -> HCINTMSK0 {
        unsafe { <HCINTMSK0>::from_ptr(self.ptr.wrapping_add(1292).cast()) }
    }
    #[doc = "0x510 - Host Channel 0 Transfer Size Register"]
    #[inline(always)]
    pub const fn hctsiz0(self) -> HCTSIZ0 {
        unsafe { <HCTSIZ0>::from_ptr(self.ptr.wrapping_add(1296).cast()) }
    }
    #[doc = "0x514 - Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma0(self) -> HCDMA0 {
        unsafe { <HCDMA0>::from_ptr(self.ptr.wrapping_add(1300).cast()) }
    }
    #[doc = "0x51c - Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab0(self) -> HCDMAB0 {
        unsafe { <HCDMAB0>::from_ptr(self.ptr.wrapping_add(1308).cast()) }
    }
    #[doc = "0x520 - Host Channel 1 Characteristics Register"]
    #[inline(always)]
    pub const fn hcchar1(self) -> HCCHAR1 {
        unsafe { <HCCHAR1>::from_ptr(self.ptr.wrapping_add(1312).cast()) }
    }
    #[doc = "0x528 - Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint1(self) -> HCINT1 {
        unsafe { <HCINT1>::from_ptr(self.ptr.wrapping_add(1320).cast()) }
    }
    #[doc = "0x52c - Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk1(self) -> HCINTMSK1 {
        unsafe { <HCINTMSK1>::from_ptr(self.ptr.wrapping_add(1324).cast()) }
    }
    #[doc = "0x530 - Host Channel 1 Transfer Size Register"]
    #[inline(always)]
    pub const fn hctsiz1(self) -> HCTSIZ1 {
        unsafe { <HCTSIZ1>::from_ptr(self.ptr.wrapping_add(1328).cast()) }
    }
    #[doc = "0x534 - Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma1(self) -> HCDMA1 {
        unsafe { <HCDMA1>::from_ptr(self.ptr.wrapping_add(1332).cast()) }
    }
    #[doc = "0x53c - Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab1(self) -> HCDMAB1 {
        unsafe { <HCDMAB1>::from_ptr(self.ptr.wrapping_add(1340).cast()) }
    }
    #[doc = "0x540 - Host Channel 2 Characteristics Register"]
    #[inline(always)]
    pub const fn hcchar2(self) -> HCCHAR2 {
        unsafe { <HCCHAR2>::from_ptr(self.ptr.wrapping_add(1344).cast()) }
    }
    #[doc = "0x548 - Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint2(self) -> HCINT2 {
        unsafe { <HCINT2>::from_ptr(self.ptr.wrapping_add(1352).cast()) }
    }
    #[doc = "0x54c - Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk2(self) -> HCINTMSK2 {
        unsafe { <HCINTMSK2>::from_ptr(self.ptr.wrapping_add(1356).cast()) }
    }
    #[doc = "0x550 - Host Channel 2 Transfer Size Register"]
    #[inline(always)]
    pub const fn hctsiz2(self) -> HCTSIZ2 {
        unsafe { <HCTSIZ2>::from_ptr(self.ptr.wrapping_add(1360).cast()) }
    }
    #[doc = "0x554 - Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma2(self) -> HCDMA2 {
        unsafe { <HCDMA2>::from_ptr(self.ptr.wrapping_add(1364).cast()) }
    }
    #[doc = "0x55c - Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab2(self) -> HCDMAB2 {
        unsafe { <HCDMAB2>::from_ptr(self.ptr.wrapping_add(1372).cast()) }
    }
    #[doc = "0x560 - Host Channel 3 Characteristics Register"]
    #[inline(always)]
    pub const fn hcchar3(self) -> HCCHAR3 {
        unsafe { <HCCHAR3>::from_ptr(self.ptr.wrapping_add(1376).cast()) }
    }
    #[doc = "0x568 - Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint3(self) -> HCINT3 {
        unsafe { <HCINT3>::from_ptr(self.ptr.wrapping_add(1384).cast()) }
    }
    #[doc = "0x56c - Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk3(self) -> HCINTMSK3 {
        unsafe { <HCINTMSK3>::from_ptr(self.ptr.wrapping_add(1388).cast()) }
    }
    #[doc = "0x570 - Host Channel 3 Transfer Size Register"]
    #[inline(always)]
    pub const fn hctsiz3(self) -> HCTSIZ3 {
        unsafe { <HCTSIZ3>::from_ptr(self.ptr.wrapping_add(1392).cast()) }
    }
    #[doc = "0x574 - Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma3(self) -> HCDMA3 {
        unsafe { <HCDMA3>::from_ptr(self.ptr.wrapping_add(1396).cast()) }
    }
    #[doc = "0x57c - Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab3(self) -> HCDMAB3 {
        unsafe { <HCDMAB3>::from_ptr(self.ptr.wrapping_add(1404).cast()) }
    }
    #[doc = "0x580 - Host Channel 4 Characteristics Register"]
    #[inline(always)]
    pub const fn hcchar4(self) -> HCCHAR4 {
        unsafe { <HCCHAR4>::from_ptr(self.ptr.wrapping_add(1408).cast()) }
    }
    #[doc = "0x588 - Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint4(self) -> HCINT4 {
        unsafe { <HCINT4>::from_ptr(self.ptr.wrapping_add(1416).cast()) }
    }
    #[doc = "0x58c - Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk4(self) -> HCINTMSK4 {
        unsafe { <HCINTMSK4>::from_ptr(self.ptr.wrapping_add(1420).cast()) }
    }
    #[doc = "0x590 - Host Channel 4 Transfer Size Register"]
    #[inline(always)]
    pub const fn hctsiz4(self) -> HCTSIZ4 {
        unsafe { <HCTSIZ4>::from_ptr(self.ptr.wrapping_add(1424).cast()) }
    }
    #[doc = "0x594 - Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma4(self) -> HCDMA4 {
        unsafe { <HCDMA4>::from_ptr(self.ptr.wrapping_add(1428).cast()) }
    }
    #[doc = "0x59c - Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab4(self) -> HCDMAB4 {
        unsafe { <HCDMAB4>::from_ptr(self.ptr.wrapping_add(1436).cast()) }
    }
    #[doc = "0x5a0 - Host Channel 5 Characteristics Register"]
    #[inline(always)]
    pub const fn hcchar5(self) -> HCCHAR5 {
        unsafe { <HCCHAR5>::from_ptr(self.ptr.wrapping_add(1440).cast()) }
    }
    #[doc = "0x5a8 - Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint5(self) -> HCINT5 {
        unsafe { <HCINT5>::from_ptr(self.ptr.wrapping_add(1448).cast()) }
    }
    #[doc = "0x5ac - Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk5(self) -> HCINTMSK5 {
        unsafe { <HCINTMSK5>::from_ptr(self.ptr.wrapping_add(1452).cast()) }
    }
    #[doc = "0x5b0 - Host Channel 5 Transfer Size Register"]
    #[inline(always)]
    pub const fn hctsiz5(self) -> HCTSIZ5 {
        unsafe { <HCTSIZ5>::from_ptr(self.ptr.wrapping_add(1456).cast()) }
    }
    #[doc = "0x5b4 - Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma5(self) -> HCDMA5 {
        unsafe { <HCDMA5>::from_ptr(self.ptr.wrapping_add(1460).cast()) }
    }
    #[doc = "0x5bc - Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab5(self) -> HCDMAB5 {
        unsafe { <HCDMAB5>::from_ptr(self.ptr.wrapping_add(1468).cast()) }
    }
    #[doc = "0x5c0 - Host Channel 6 Characteristics Register"]
    #[inline(always)]
    pub const fn hcchar6(self) -> HCCHAR6 {
        unsafe { <HCCHAR6>::from_ptr(self.ptr.wrapping_add(1472).cast()) }
    }
    #[doc = "0x5c8 - Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint6(self) -> HCINT6 {
        unsafe { <HCINT6>::from_ptr(self.ptr.wrapping_add(1480).cast()) }
    }
    #[doc = "0x5cc - Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk6(self) -> HCINTMSK6 {
        unsafe { <HCINTMSK6>::from_ptr(self.ptr.wrapping_add(1484).cast()) }
    }
    #[doc = "0x5d0 - Host Channel 6 Transfer Size Register"]
    #[inline(always)]
    pub const fn hctsiz6(self) -> HCTSIZ6 {
        unsafe { <HCTSIZ6>::from_ptr(self.ptr.wrapping_add(1488).cast()) }
    }
    #[doc = "0x5d4 - Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma6(self) -> HCDMA6 {
        unsafe { <HCDMA6>::from_ptr(self.ptr.wrapping_add(1492).cast()) }
    }
    #[doc = "0x5dc - Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab6(self) -> HCDMAB6 {
        unsafe { <HCDMAB6>::from_ptr(self.ptr.wrapping_add(1500).cast()) }
    }
    #[doc = "0x5e0 - Host Channel 7 Characteristics Register"]
    #[inline(always)]
    pub const fn hcchar7(self) -> HCCHAR7 {
        unsafe { <HCCHAR7>::from_ptr(self.ptr.wrapping_add(1504).cast()) }
    }
    #[doc = "0x5e8 - Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
    #[inline(always)]
    pub const fn hcint7(self) -> HCINT7 {
        unsafe { <HCINT7>::from_ptr(self.ptr.wrapping_add(1512).cast()) }
    }
    #[doc = "0x5ec - Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
    #[inline(always)]
    pub const fn hcintmsk7(self) -> HCINTMSK7 {
        unsafe { <HCINTMSK7>::from_ptr(self.ptr.wrapping_add(1516).cast()) }
    }
    #[doc = "0x5f0 - Host Channel 7 Transfer Size Register"]
    #[inline(always)]
    pub const fn hctsiz7(self) -> HCTSIZ7 {
        unsafe { <HCTSIZ7>::from_ptr(self.ptr.wrapping_add(1520).cast()) }
    }
    #[doc = "0x5f4 - Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
    #[inline(always)]
    pub const fn hcdma7(self) -> HCDMA7 {
        unsafe { <HCDMA7>::from_ptr(self.ptr.wrapping_add(1524).cast()) }
    }
    #[doc = "0x5fc - Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
    #[inline(always)]
    pub const fn hcdmab7(self) -> HCDMAB7 {
        unsafe { <HCDMAB7>::from_ptr(self.ptr.wrapping_add(1532).cast()) }
    }
    #[doc = "0x800 - Device Configuration Register This register configures the core in Device mode after power-on or after certain control commands or enumeration. Do not make changes to this register after initial programming."]
    #[inline(always)]
    pub const fn dcfg(self) -> DCFG {
        unsafe { <DCFG>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - Device Control Register"]
    #[inline(always)]
    pub const fn dctl(self) -> DCTL {
        unsafe { <DCTL>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x808 - Device Status Register This register indicates the status of the core with respect to USB-related events. It must be read on interrupts from Device All Interrupts (DAINT) register."]
    #[inline(always)]
    pub const fn dsts(self) -> DSTS {
        unsafe { <DSTS>::from_ptr(self.ptr.wrapping_add(2056).cast()) }
    }
    #[doc = "0x810 - Device IN Endpoint Common Interrupt Mask Register This register works with each of the Device IN Endpoint Interrupt (DIEPINTn) registers for all endpoints to generate an interrupt per IN endpoint. The IN endpoint interrupt for a specific status in the DIEPINTn register can be masked by writing to the corresponding bit in this register. Status bits are masked by default."]
    #[inline(always)]
    pub const fn diepmsk(self) -> DIEPMSK {
        unsafe { <DIEPMSK>::from_ptr(self.ptr.wrapping_add(2064).cast()) }
    }
    #[doc = "0x814 - Device OUT Endpoint Common Interrupt Mask Register This register works with each of the Device OUT Endpoint Interrupt (DOEPINTn) registers for all endpoints to generate an interrupt per OUT endpoint. The OUT endpoint interrupt for a specific status in the DOEPINTn register can be masked by writing into the corresponding bit in this register. Status bits are masked by default."]
    #[inline(always)]
    pub const fn doepmsk(self) -> DOEPMSK {
        unsafe { <DOEPMSK>::from_ptr(self.ptr.wrapping_add(2068).cast()) }
    }
    #[doc = "0x818 - Device All Endpoints Interrupt Register When a significant event occurs on an endpoint, a Device All Endpoints Interrupt register interrupts the application using the Device OUT Endpoints Interrupt bit or Device IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively). This is shown in Figure 5-2. There is one interrupt bit per endpoint, up to a maximum of 16 bits for OUT endpoints and 16 bits for IN endpoints. For a bidirectional endpoint, the corresponding IN and OUT interrupt bits are used. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Device Endpoint-n Interrupt register (DIEPINTn/DOEPINTn)."]
    #[inline(always)]
    pub const fn daint(self) -> DAINT {
        unsafe { <DAINT>::from_ptr(self.ptr.wrapping_add(2072).cast()) }
    }
    #[doc = "0x81c - Device All Endpoints Interrupt Mask Register The Device Endpoint Interrupt Mask register works with the Device Endpoint Interrupt register to interrupt the application when an event occurs on a device endpoint. However, the Device All Endpoints Interrupt (DAINT) register bit corresponding to that interrupt is still set."]
    #[inline(always)]
    pub const fn daintmsk(self) -> DAINTMSK {
        unsafe { <DAINTMSK>::from_ptr(self.ptr.wrapping_add(2076).cast()) }
    }
    #[doc = "0x828 - Device VBUS Discharge Time Register This register specifies the VBUS discharge time after VBUS pulsing during SRP."]
    #[inline(always)]
    pub const fn dvbusdis(self) -> DVBUSDIS {
        unsafe { <DVBUSDIS>::from_ptr(self.ptr.wrapping_add(2088).cast()) }
    }
    #[doc = "0x82c - Device VBUS Pulsing Time Register"]
    #[inline(always)]
    pub const fn dvbuspulse(self) -> DVBUSPULSE {
        unsafe { <DVBUSPULSE>::from_ptr(self.ptr.wrapping_add(2092).cast()) }
    }
    #[doc = "0x830 - Device Threshold Control Register"]
    #[inline(always)]
    pub const fn dthrctl(self) -> DTHRCTL {
        unsafe { <DTHRCTL>::from_ptr(self.ptr.wrapping_add(2096).cast()) }
    }
    #[doc = "0x834 - Device IN Endpoint FIFO Empty Interrupt Mask Register This register is valid only in Dedicated FIFO operation (OTG_EN_DED_TX_FIFO = 1). This register is used to control the IN endpoint FIFO empty interrupt generation (DIEPINTn.TxfEmp)."]
    #[inline(always)]
    pub const fn diepempmsk(self) -> DIEPEMPMSK {
        unsafe { <DIEPEMPMSK>::from_ptr(self.ptr.wrapping_add(2100).cast()) }
    }
    #[doc = "0x900 - Device Control IN Endpoint 0 Control Register"]
    #[inline(always)]
    pub const fn diepctl0(self) -> DIEPCTL0 {
        unsafe { <DIEPCTL0>::from_ptr(self.ptr.wrapping_add(2304).cast()) }
    }
    #[doc = "0x908 - Device IN Endpoint 0 Interrupt Register This register indicates the status of an endpoint with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the OUT Endpoints Interrupt bit or IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively) is set. Before the application can read this register, it must first read the Device All Endpoints Interrupt (DAINT) register to get the exact endpoint number for the Device Endpoint-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the DAINT and GINTSTS registers"]
    #[inline(always)]
    pub const fn diepint0(self) -> DIEPINT0 {
        unsafe { <DIEPINT0>::from_ptr(self.ptr.wrapping_add(2312).cast()) }
    }
    #[doc = "0x910 - Device IN Endpoint 0 Transfer Size Register The application must modify this register before enabling endpoint 0. Once endpoint 0 is enabled using Endpoint Enable bit of the Device Control Endpoint 0 Control registers (DIEPCTL0.EPEna/DOEPCTL0.EPEna), the core modifies this register. The application can only read this register once the core has cleared the Endpoint Enable bit. Nonzero endpoints use the registers for endpoints 115. When Scatter/Gather DMA mode is enabled, this register must not be programmed by the application. If the application reads this register when Scatter/Gather DMA mode is enabled, the core returns all zeros."]
    #[inline(always)]
    pub const fn dieptsiz0(self) -> DIEPTSIZ0 {
        unsafe { <DIEPTSIZ0>::from_ptr(self.ptr.wrapping_add(2320).cast()) }
    }
    #[doc = "0x914 - Device IN Endpoint 0 DMA Address Register"]
    #[inline(always)]
    pub const fn diepdma0(self) -> DIEPDMA0 {
        unsafe { <DIEPDMA0>::from_ptr(self.ptr.wrapping_add(2324).cast()) }
    }
    #[doc = "0x918 - Device IN Endpoint Transmit FIFO Status Register 0"]
    #[inline(always)]
    pub const fn dtxfsts0(self) -> DTXFSTS0 {
        unsafe { <DTXFSTS0>::from_ptr(self.ptr.wrapping_add(2328).cast()) }
    }
    #[doc = "0x91c - Device IN Endpoint 16 Buffer Address Register"]
    #[inline(always)]
    pub const fn diepdmab0(self) -> DIEPDMAB0 {
        unsafe { <DIEPDMAB0>::from_ptr(self.ptr.wrapping_add(2332).cast()) }
    }
    #[doc = "0x920 - Device Control IN Endpoint 1 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl1(self) -> DIEPCTL1 {
        unsafe { <DIEPCTL1>::from_ptr(self.ptr.wrapping_add(2336).cast()) }
    }
    #[doc = "0x928 - Device IN Endpoint 1 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint1(self) -> DIEPINT1 {
        unsafe { <DIEPINT1>::from_ptr(self.ptr.wrapping_add(2344).cast()) }
    }
    #[doc = "0x930 - Device IN Endpoint 1 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz1(self) -> DIEPTSIZ1 {
        unsafe { <DIEPTSIZ1>::from_ptr(self.ptr.wrapping_add(2352).cast()) }
    }
    #[doc = "0x934 - Device IN Endpoint 1 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma1(self) -> DIEPDMA1 {
        unsafe { <DIEPDMA1>::from_ptr(self.ptr.wrapping_add(2356).cast()) }
    }
    #[doc = "0x938 - Device IN Endpoint Transmit FIFO Status Register 1 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts1(self) -> DTXFSTS1 {
        unsafe { <DTXFSTS1>::from_ptr(self.ptr.wrapping_add(2360).cast()) }
    }
    #[doc = "0x93c - Device IN Endpoint 1 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab1(self) -> DIEPDMAB1 {
        unsafe { <DIEPDMAB1>::from_ptr(self.ptr.wrapping_add(2364).cast()) }
    }
    #[doc = "0x940 - Device Control IN Endpoint 2 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl2(self) -> DIEPCTL2 {
        unsafe { <DIEPCTL2>::from_ptr(self.ptr.wrapping_add(2368).cast()) }
    }
    #[doc = "0x948 - Device IN Endpoint 2 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint2(self) -> DIEPINT2 {
        unsafe { <DIEPINT2>::from_ptr(self.ptr.wrapping_add(2376).cast()) }
    }
    #[doc = "0x950 - Device IN Endpoint 2 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz2(self) -> DIEPTSIZ2 {
        unsafe { <DIEPTSIZ2>::from_ptr(self.ptr.wrapping_add(2384).cast()) }
    }
    #[doc = "0x954 - Device IN Endpoint 2 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma2(self) -> DIEPDMA2 {
        unsafe { <DIEPDMA2>::from_ptr(self.ptr.wrapping_add(2388).cast()) }
    }
    #[doc = "0x958 - Device IN Endpoint Transmit FIFO Status Register 2 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts2(self) -> DTXFSTS2 {
        unsafe { <DTXFSTS2>::from_ptr(self.ptr.wrapping_add(2392).cast()) }
    }
    #[doc = "0x95c - Device IN Endpoint 2 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab2(self) -> DIEPDMAB2 {
        unsafe { <DIEPDMAB2>::from_ptr(self.ptr.wrapping_add(2396).cast()) }
    }
    #[doc = "0x960 - Device Control IN Endpoint 3 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl3(self) -> DIEPCTL3 {
        unsafe { <DIEPCTL3>::from_ptr(self.ptr.wrapping_add(2400).cast()) }
    }
    #[doc = "0x968 - Device IN Endpoint 3 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint3(self) -> DIEPINT3 {
        unsafe { <DIEPINT3>::from_ptr(self.ptr.wrapping_add(2408).cast()) }
    }
    #[doc = "0x970 - Device IN Endpoint 3 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz3(self) -> DIEPTSIZ3 {
        unsafe { <DIEPTSIZ3>::from_ptr(self.ptr.wrapping_add(2416).cast()) }
    }
    #[doc = "0x974 - Device IN Endpoint 3 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma3(self) -> DIEPDMA3 {
        unsafe { <DIEPDMA3>::from_ptr(self.ptr.wrapping_add(2420).cast()) }
    }
    #[doc = "0x978 - Device IN Endpoint Transmit FIFO Status Register 3 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts3(self) -> DTXFSTS3 {
        unsafe { <DTXFSTS3>::from_ptr(self.ptr.wrapping_add(2424).cast()) }
    }
    #[doc = "0x97c - Device IN Endpoint 3 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab3(self) -> DIEPDMAB3 {
        unsafe { <DIEPDMAB3>::from_ptr(self.ptr.wrapping_add(2428).cast()) }
    }
    #[doc = "0x980 - Device Control IN Endpoint 4 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl4(self) -> DIEPCTL4 {
        unsafe { <DIEPCTL4>::from_ptr(self.ptr.wrapping_add(2432).cast()) }
    }
    #[doc = "0x988 - Device IN Endpoint 4 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint4(self) -> DIEPINT4 {
        unsafe { <DIEPINT4>::from_ptr(self.ptr.wrapping_add(2440).cast()) }
    }
    #[doc = "0x990 - Device IN Endpoint 4 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz4(self) -> DIEPTSIZ4 {
        unsafe { <DIEPTSIZ4>::from_ptr(self.ptr.wrapping_add(2448).cast()) }
    }
    #[doc = "0x994 - Device IN Endpoint 4 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma4(self) -> DIEPDMA4 {
        unsafe { <DIEPDMA4>::from_ptr(self.ptr.wrapping_add(2452).cast()) }
    }
    #[doc = "0x998 - Device IN Endpoint Transmit FIFO Status Register 4 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts4(self) -> DTXFSTS4 {
        unsafe { <DTXFSTS4>::from_ptr(self.ptr.wrapping_add(2456).cast()) }
    }
    #[doc = "0x99c - Device IN Endpoint 4 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab4(self) -> DIEPDMAB4 {
        unsafe { <DIEPDMAB4>::from_ptr(self.ptr.wrapping_add(2460).cast()) }
    }
    #[doc = "0x9a0 - Device Control IN Endpoint 5 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl5(self) -> DIEPCTL5 {
        unsafe { <DIEPCTL5>::from_ptr(self.ptr.wrapping_add(2464).cast()) }
    }
    #[doc = "0x9a8 - Device IN Endpoint 5 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint5(self) -> DIEPINT5 {
        unsafe { <DIEPINT5>::from_ptr(self.ptr.wrapping_add(2472).cast()) }
    }
    #[doc = "0x9b0 - Device IN Endpoint 5 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz5(self) -> DIEPTSIZ5 {
        unsafe { <DIEPTSIZ5>::from_ptr(self.ptr.wrapping_add(2480).cast()) }
    }
    #[doc = "0x9b4 - Device IN Endpoint 5 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma5(self) -> DIEPDMA5 {
        unsafe { <DIEPDMA5>::from_ptr(self.ptr.wrapping_add(2484).cast()) }
    }
    #[doc = "0x9b8 - Device IN Endpoint Transmit FIFO Status Register 5 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts5(self) -> DTXFSTS5 {
        unsafe { <DTXFSTS5>::from_ptr(self.ptr.wrapping_add(2488).cast()) }
    }
    #[doc = "0x9bc - Device IN Endpoint 5 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab5(self) -> DIEPDMAB5 {
        unsafe { <DIEPDMAB5>::from_ptr(self.ptr.wrapping_add(2492).cast()) }
    }
    #[doc = "0x9c0 - Device Control IN Endpoint 6 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepctl6(self) -> DIEPCTL6 {
        unsafe { <DIEPCTL6>::from_ptr(self.ptr.wrapping_add(2496).cast()) }
    }
    #[doc = "0x9c8 - Device IN Endpoint 6 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepint6(self) -> DIEPINT6 {
        unsafe { <DIEPINT6>::from_ptr(self.ptr.wrapping_add(2504).cast()) }
    }
    #[doc = "0x9d0 - Device IN Endpoint 6 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dieptsiz6(self) -> DIEPTSIZ6 {
        unsafe { <DIEPTSIZ6>::from_ptr(self.ptr.wrapping_add(2512).cast()) }
    }
    #[doc = "0x9d4 - Device IN Endpoint 6 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdma6(self) -> DIEPDMA6 {
        unsafe { <DIEPDMA6>::from_ptr(self.ptr.wrapping_add(2516).cast()) }
    }
    #[doc = "0x9d8 - Device IN Endpoint Transmit FIFO Status Register 6 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn dtxfsts6(self) -> DTXFSTS6 {
        unsafe { <DTXFSTS6>::from_ptr(self.ptr.wrapping_add(2520).cast()) }
    }
    #[doc = "0x9dc - Device IN Endpoint 6 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
    #[inline(always)]
    pub const fn diepdmab6(self) -> DIEPDMAB6 {
        unsafe { <DIEPDMAB6>::from_ptr(self.ptr.wrapping_add(2524).cast()) }
    }
    #[doc = "0xb00 - Device Control OUT Endpoint 0 Control Register"]
    #[inline(always)]
    pub const fn doepctl0(self) -> DOEPCTL0 {
        unsafe { <DOEPCTL0>::from_ptr(self.ptr.wrapping_add(2816).cast()) }
    }
    #[doc = "0xb08 - Device OUT Endpoint 0 Interrupt Register"]
    #[inline(always)]
    pub const fn doepint0(self) -> DOEPINT0 {
        unsafe { <DOEPINT0>::from_ptr(self.ptr.wrapping_add(2824).cast()) }
    }
    #[doc = "0xb10 - Device OUT Endpoint 0 Transfer Size Register"]
    #[inline(always)]
    pub const fn doeptsiz0(self) -> DOEPTSIZ0 {
        unsafe { <DOEPTSIZ0>::from_ptr(self.ptr.wrapping_add(2832).cast()) }
    }
    #[doc = "0xb14 - Device OUT Endpoint 0 DMA Address Register"]
    #[inline(always)]
    pub const fn doepdma0(self) -> DOEPDMA0 {
        unsafe { <DOEPDMA0>::from_ptr(self.ptr.wrapping_add(2836).cast()) }
    }
    #[doc = "0xb1c - Device OUT Endpoint 16 Buffer Address Register"]
    #[inline(always)]
    pub const fn doepdmab0(self) -> DOEPDMAB0 {
        unsafe { <DOEPDMAB0>::from_ptr(self.ptr.wrapping_add(2844).cast()) }
    }
    #[doc = "0xb20 - Device Control OUT Endpoint 1 Control Register"]
    #[inline(always)]
    pub const fn doepctl1(self) -> DOEPCTL1 {
        unsafe { <DOEPCTL1>::from_ptr(self.ptr.wrapping_add(2848).cast()) }
    }
    #[doc = "0xb28 - Device OUT Endpoint 1 Interrupt Register"]
    #[inline(always)]
    pub const fn doepint1(self) -> DOEPINT1 {
        unsafe { <DOEPINT1>::from_ptr(self.ptr.wrapping_add(2856).cast()) }
    }
    #[doc = "0xb30 - Device OUT Endpoint 1 Transfer Size Register"]
    #[inline(always)]
    pub const fn doeptsiz1(self) -> DOEPTSIZ1 {
        unsafe { <DOEPTSIZ1>::from_ptr(self.ptr.wrapping_add(2864).cast()) }
    }
    #[doc = "0xb34 - Device OUT Endpoint 1 DMA Address Register"]
    #[inline(always)]
    pub const fn doepdma1(self) -> DOEPDMA1 {
        unsafe { <DOEPDMA1>::from_ptr(self.ptr.wrapping_add(2868).cast()) }
    }
    #[doc = "0xb3c - Device OUT Endpoint 1 Buffer Address Register"]
    #[inline(always)]
    pub const fn doepdmab1(self) -> DOEPDMAB1 {
        unsafe { <DOEPDMAB1>::from_ptr(self.ptr.wrapping_add(2876).cast()) }
    }
    #[doc = "0xb40 - Device Control OUT Endpoint 2 Control Register"]
    #[inline(always)]
    pub const fn doepctl2(self) -> DOEPCTL2 {
        unsafe { <DOEPCTL2>::from_ptr(self.ptr.wrapping_add(2880).cast()) }
    }
    #[doc = "0xb48 - Device OUT Endpoint 2 Interrupt Register"]
    #[inline(always)]
    pub const fn doepint2(self) -> DOEPINT2 {
        unsafe { <DOEPINT2>::from_ptr(self.ptr.wrapping_add(2888).cast()) }
    }
    #[doc = "0xb50 - Device OUT Endpoint 2 Transfer Size Register"]
    #[inline(always)]
    pub const fn doeptsiz2(self) -> DOEPTSIZ2 {
        unsafe { <DOEPTSIZ2>::from_ptr(self.ptr.wrapping_add(2896).cast()) }
    }
    #[doc = "0xb54 - Device OUT Endpoint 2 DMA Address Register"]
    #[inline(always)]
    pub const fn doepdma2(self) -> DOEPDMA2 {
        unsafe { <DOEPDMA2>::from_ptr(self.ptr.wrapping_add(2900).cast()) }
    }
    #[doc = "0xb5c - Device OUT Endpoint 2 Buffer Address Register"]
    #[inline(always)]
    pub const fn doepdmab2(self) -> DOEPDMAB2 {
        unsafe { <DOEPDMAB2>::from_ptr(self.ptr.wrapping_add(2908).cast()) }
    }
    #[doc = "0xb60 - Device Control OUT Endpoint 3 Control Register"]
    #[inline(always)]
    pub const fn doepctl3(self) -> DOEPCTL3 {
        unsafe { <DOEPCTL3>::from_ptr(self.ptr.wrapping_add(2912).cast()) }
    }
    #[doc = "0xb68 - Device OUT Endpoint 3 Interrupt Register"]
    #[inline(always)]
    pub const fn doepint3(self) -> DOEPINT3 {
        unsafe { <DOEPINT3>::from_ptr(self.ptr.wrapping_add(2920).cast()) }
    }
    #[doc = "0xb70 - Device OUT Endpoint 3 Transfer Size Register"]
    #[inline(always)]
    pub const fn doeptsiz3(self) -> DOEPTSIZ3 {
        unsafe { <DOEPTSIZ3>::from_ptr(self.ptr.wrapping_add(2928).cast()) }
    }
    #[doc = "0xb74 - Device OUT Endpoint 3 DMA Address Register"]
    #[inline(always)]
    pub const fn doepdma3(self) -> DOEPDMA3 {
        unsafe { <DOEPDMA3>::from_ptr(self.ptr.wrapping_add(2932).cast()) }
    }
    #[doc = "0xb7c - Device OUT Endpoint 3 Buffer Address Register"]
    #[inline(always)]
    pub const fn doepdmab3(self) -> DOEPDMAB3 {
        unsafe { <DOEPDMAB3>::from_ptr(self.ptr.wrapping_add(2940).cast()) }
    }
    #[doc = "0xb80 - Device Control OUT Endpoint 4 Control Register"]
    #[inline(always)]
    pub const fn doepctl4(self) -> DOEPCTL4 {
        unsafe { <DOEPCTL4>::from_ptr(self.ptr.wrapping_add(2944).cast()) }
    }
    #[doc = "0xb88 - Device OUT Endpoint 4 Interrupt Register"]
    #[inline(always)]
    pub const fn doepint4(self) -> DOEPINT4 {
        unsafe { <DOEPINT4>::from_ptr(self.ptr.wrapping_add(2952).cast()) }
    }
    #[doc = "0xb90 - Device OUT Endpoint 4 Transfer Size Register"]
    #[inline(always)]
    pub const fn doeptsiz4(self) -> DOEPTSIZ4 {
        unsafe { <DOEPTSIZ4>::from_ptr(self.ptr.wrapping_add(2960).cast()) }
    }
    #[doc = "0xb94 - Device OUT Endpoint 4 DMA Address Register"]
    #[inline(always)]
    pub const fn doepdma4(self) -> DOEPDMA4 {
        unsafe { <DOEPDMA4>::from_ptr(self.ptr.wrapping_add(2964).cast()) }
    }
    #[doc = "0xb9c - Device OUT Endpoint 4 Buffer Address Register"]
    #[inline(always)]
    pub const fn doepdmab4(self) -> DOEPDMAB4 {
        unsafe { <DOEPDMAB4>::from_ptr(self.ptr.wrapping_add(2972).cast()) }
    }
    #[doc = "0xba0 - Device Control OUT Endpoint 5 Control Register"]
    #[inline(always)]
    pub const fn doepctl5(self) -> DOEPCTL5 {
        unsafe { <DOEPCTL5>::from_ptr(self.ptr.wrapping_add(2976).cast()) }
    }
    #[doc = "0xba8 - Device OUT Endpoint 5 Interrupt Register"]
    #[inline(always)]
    pub const fn doepint5(self) -> DOEPINT5 {
        unsafe { <DOEPINT5>::from_ptr(self.ptr.wrapping_add(2984).cast()) }
    }
    #[doc = "0xbb0 - Device OUT Endpoint 5 Transfer Size Register"]
    #[inline(always)]
    pub const fn doeptsiz5(self) -> DOEPTSIZ5 {
        unsafe { <DOEPTSIZ5>::from_ptr(self.ptr.wrapping_add(2992).cast()) }
    }
    #[doc = "0xbb4 - Device OUT Endpoint 5 DMA Address Register"]
    #[inline(always)]
    pub const fn doepdma5(self) -> DOEPDMA5 {
        unsafe { <DOEPDMA5>::from_ptr(self.ptr.wrapping_add(2996).cast()) }
    }
    #[doc = "0xbbc - Device OUT Endpoint 5 Buffer Address Register"]
    #[inline(always)]
    pub const fn doepdmab5(self) -> DOEPDMAB5 {
        unsafe { <DOEPDMAB5>::from_ptr(self.ptr.wrapping_add(3004).cast()) }
    }
    #[doc = "0xbc0 - Device Control OUT Endpoint 6 Control Register"]
    #[inline(always)]
    pub const fn doepctl6(self) -> DOEPCTL6 {
        unsafe { <DOEPCTL6>::from_ptr(self.ptr.wrapping_add(3008).cast()) }
    }
    #[doc = "0xbc8 - Device OUT Endpoint 6 Interrupt Register"]
    #[inline(always)]
    pub const fn doepint6(self) -> DOEPINT6 {
        unsafe { <DOEPINT6>::from_ptr(self.ptr.wrapping_add(3016).cast()) }
    }
    #[doc = "0xbd0 - Device OUT Endpoint 6 Transfer Size Register"]
    #[inline(always)]
    pub const fn doeptsiz6(self) -> DOEPTSIZ6 {
        unsafe { <DOEPTSIZ6>::from_ptr(self.ptr.wrapping_add(3024).cast()) }
    }
    #[doc = "0xbd4 - Device OUT Endpoint 6 DMA Address Register"]
    #[inline(always)]
    pub const fn doepdma6(self) -> DOEPDMA6 {
        unsafe { <DOEPDMA6>::from_ptr(self.ptr.wrapping_add(3028).cast()) }
    }
    #[doc = "0xbdc - Device OUT Endpoint 6 Buffer Address Register"]
    #[inline(always)]
    pub const fn doepdmab6(self) -> DOEPDMAB6 {
        unsafe { <DOEPDMAB6>::from_ptr(self.ptr.wrapping_add(3036).cast()) }
    }
    #[doc = "0xe00 - Power and Clock Gating Control Register"]
    #[inline(always)]
    pub const fn pcgcctl(self) -> PCGCCTL {
        unsafe { <PCGCCTL>::from_ptr(self.ptr.wrapping_add(3584).cast()) }
    }
}
#[doc = "OTG Control and Status Register The OTG Control and Status register controls the behavior and reflects the status of the OTG function of the controller.\n\nRead-write, reset value `0x0001_0000`. Fields: [`R`](gotgctl::R), [`W`](gotgctl::W)."]
pub type GOTGCTL = crate::Reg<gotgctl::GOTGCTL_SPEC>;
#[doc = "OTG Control and Status Register The OTG Control and Status register controls the behavior and reflects the status of the OTG function of the controller."]
pub mod gotgctl;
#[doc = "OTG Interrupt Register The application reads this register whenever there is an OTG interrupt and clears the bits in this register to clear the OTG interrupt.\n\nRead-write, reset value `0`. Fields: [`R`](gotgint::R), [`W`](gotgint::W)."]
pub type GOTGINT = crate::Reg<gotgint::GOTGINT_SPEC>;
#[doc = "OTG Interrupt Register The application reads this register whenever there is an OTG interrupt and clears the bits in this register to clear the OTG interrupt."]
pub mod gotgint;
#[doc = "AHB Configuration Register This register can be used to configure the core after power-on or a change in mode. This register mainly contains AHB system-related configuration parameters. Do not change this register after the initial programming. The application must program this register before starting any transactions on either the AHB or the USB.\n\nRead-write, reset value `0`. Fields: [`R`](gahbcfg::R), [`W`](gahbcfg::W)."]
pub type GAHBCFG = crate::Reg<gahbcfg::GAHBCFG_SPEC>;
#[doc = "AHB Configuration Register This register can be used to configure the core after power-on or a change in mode. This register mainly contains AHB system-related configuration parameters. Do not change this register after the initial programming. The application must program this register before starting any transactions on either the AHB or the USB."]
pub mod gahbcfg;
#[doc = "USB Configuration Register This register can be used to configure the core after power-on or a changing to Host mode or Device mode. It contains USB and USB-PHY related configuration parameters. The application must program this register before starting any transactions on either the AHB or the USB. Do not make changes to this register after the initial programming.\n\nRead-write, reset value `0x1440`. Fields: [`R`](gusbcfg::R), [`W`](gusbcfg::W)."]
pub type GUSBCFG = crate::Reg<gusbcfg::GUSBCFG_SPEC>;
#[doc = "USB Configuration Register This register can be used to configure the core after power-on or a changing to Host mode or Device mode. It contains USB and USB-PHY related configuration parameters. The application must program this register before starting any transactions on either the AHB or the USB. Do not make changes to this register after the initial programming."]
pub mod gusbcfg;
#[doc = "Reset Register The application uses this register to reset various hardware features inside the controller.\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](grstctl::R), [`W`](grstctl::W)."]
pub type GRSTCTL = crate::Reg<grstctl::GRSTCTL_SPEC>;
#[doc = "Reset Register The application uses this register to reset various hardware features inside the controller."]
pub mod grstctl;
#[doc = "Interrupt Register This register interrupts the application for system-level events in the current mode (Device mode or Host mode). Some of the bits in this register are valid only in Host mode, while others are valid in Device mode only. This register also indicates the current mode. To clear the interrupt status bits of type R_SS_WC, the application must write 1'b1 into the bit. The FIFO status interrupts are read only; once software reads from or writes to the FIFO while servicing these interrupts, FIFO interrupt conditions are cleared automatically. The application must clear the GINTSTS register at initialization before unmasking the interrupt bit to avoid any interrupts generated prior to initialization. Note: Read the reset value of GINTSTS.CurMod only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires.\n\nRead-write, reset value `0x0400_0020`. Fields: [`R`](gintsts::R), [`W`](gintsts::W)."]
pub type GINTSTS = crate::Reg<gintsts::GINTSTS_SPEC>;
#[doc = "Interrupt Register This register interrupts the application for system-level events in the current mode (Device mode or Host mode). Some of the bits in this register are valid only in Host mode, while others are valid in Device mode only. This register also indicates the current mode. To clear the interrupt status bits of type R_SS_WC, the application must write 1'b1 into the bit. The FIFO status interrupts are read only; once software reads from or writes to the FIFO while servicing these interrupts, FIFO interrupt conditions are cleared automatically. The application must clear the GINTSTS register at initialization before unmasking the interrupt bit to avoid any interrupts generated prior to initialization. Note: Read the reset value of GINTSTS.CurMod only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
pub mod gintsts;
#[doc = "Interrupt Mask Register This register works with the Interrupt Register (GINTSTS) to interrupt the application. When an interrupt bit is masked, the interrupt associated with that bit is not generated. However, the GINTSTS register bit corresponding to that interrupt is still set. Note: The fields of this register change depending on host or device mode.\n\nRead-write, reset value `0`. Fields: [`R`](gintmsk::R), [`W`](gintmsk::W)."]
pub type GINTMSK = crate::Reg<gintmsk::GINTMSK_SPEC>;
#[doc = "Interrupt Mask Register This register works with the Interrupt Register (GINTSTS) to interrupt the application. When an interrupt bit is masked, the interrupt associated with that bit is not generated. However, the GINTSTS register bit corresponding to that interrupt is still set. Note: The fields of this register change depending on host or device mode."]
pub mod gintmsk;
#[doc = "Receive Status Debug Read Register A read to the Receive Status Debug Read register returns the contents of the top of the Receive FIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status read when the receive FIFO is empty and returns a value of 32'h0000_0000. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation.\n\nRead-only, reset value `0`. Fields: [`R`](grxstsr::R)."]
pub type GRXSTSR = crate::Reg<grxstsr::GRXSTSR_SPEC>;
#[doc = "Receive Status Debug Read Register A read to the Receive Status Debug Read register returns the contents of the top of the Receive FIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status read when the receive FIFO is empty and returns a value of 32'h0000_0000. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation."]
pub mod grxstsr;
#[doc = "Receive Status Read/Pop Register A read to the Receive Status Read and Pop register returns the contents of the top of the Receive FIFO and additionally pops the top data entry out of the RxFIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status pop/read when the receive FIFO is empty and returns a value of 32'h0000_0000. The application must only pop the Receive Status FIFO when the Receive FIFO Non-Empty bit of the Core Interrupt register (GINTSTS.RxFLvl) is asserted. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation.\n\nRead-only, reset value `0`. Fields: [`R`](grxstsp::R)."]
pub type GRXSTSP = crate::Reg<grxstsp::GRXSTSP_SPEC>;
#[doc = "Receive Status Read/Pop Register A read to the Receive Status Read and Pop register returns the contents of the top of the Receive FIFO and additionally pops the top data entry out of the RxFIFO. The receive status contents must be interpreted differently in Host and Device modes. The core ignores the receive status pop/read when the receive FIFO is empty and returns a value of 32'h0000_0000. The application must only pop the Receive Status FIFO when the Receive FIFO Non-Empty bit of the Core Interrupt register (GINTSTS.RxFLvl) is asserted. Note: - Use of these fields vary based on whether the core is functioning as a host or a device. - Do not read this register's reset value before configuring the core because the read value is 'X' in the simulation."]
pub mod grxstsp;
#[doc = "Receive FIFO Size Register The application can program the RAM size that must be allocated to the RxFIFO.\n\nRead-write, reset value `0x0100`. Fields: [`R`](grxfsiz::R), [`W`](grxfsiz::W)."]
pub type GRXFSIZ = crate::Reg<grxfsiz::GRXFSIZ_SPEC>;
#[doc = "Receive FIFO Size Register The application can program the RAM size that must be allocated to the RxFIFO."]
pub mod grxfsiz;
#[doc = "Non-periodic Transmit FIFO Size Register The application can program the RAM size and the memory start address for the Non-periodic TxFIFO Note: The fields of this register change depending on host or device mode.\n\nRead-write, reset value `0x0100_0100`. Fields: [`R`](gnptxfsiz::R), [`W`](gnptxfsiz::W)."]
pub type GNPTXFSIZ = crate::Reg<gnptxfsiz::GNPTXFSIZ_SPEC>;
#[doc = "Non-periodic Transmit FIFO Size Register The application can program the RAM size and the memory start address for the Non-periodic TxFIFO Note: The fields of this register change depending on host or device mode."]
pub mod gnptxfsiz;
#[doc = "Non-periodic Transmit FIFO/Queue Status Register In Device mode, this register is valid only in Shared FIFO operation. This read-only register contains the free space information for the Non-periodic TxFIFO and the Non-periodic Transmit Request Queue.\n\nRead-only, reset value `0x0004_0100`. Fields: [`R`](gnptxsts::R)."]
pub type GNPTXSTS = crate::Reg<gnptxsts::GNPTXSTS_SPEC>;
#[doc = "Non-periodic Transmit FIFO/Queue Status Register In Device mode, this register is valid only in Shared FIFO operation. This read-only register contains the free space information for the Non-periodic TxFIFO and the Non-periodic Transmit Request Queue."]
pub mod gnptxsts;
#[doc = "Synopsys ID Register This read-only register contains the release number of the core being used.\n\nRead-only, reset value `0x4f54_400a`. Fields: [`R`](gsnpsid::R)."]
pub type GSNPSID = crate::Reg<gsnpsid::GSNPSID_SPEC>;
#[doc = "Synopsys ID Register This read-only register contains the release number of the core being used."]
pub mod gsnpsid;
#[doc = "User Hardware Configuration 1 Register This register contains the logical endpoint direction(s) selected using coreConsultant.\n\nRead-only, reset value `0`. Fields: [`R`](ghwcfg1::R)."]
pub type GHWCFG1 = crate::Reg<ghwcfg1::GHWCFG1_SPEC>;
#[doc = "User Hardware Configuration 1 Register This register contains the logical endpoint direction(s) selected using coreConsultant."]
pub mod ghwcfg1;
#[doc = "User Hardware Configuration 2 Register This register contains configuration options selected using coreConsultant.\n\nRead-only, reset value `0x224d_d930`. Fields: [`R`](ghwcfg2::R)."]
pub type GHWCFG2 = crate::Reg<ghwcfg2::GHWCFG2_SPEC>;
#[doc = "User Hardware Configuration 2 Register This register contains configuration options selected using coreConsultant."]
pub mod ghwcfg2;
#[doc = "User Hardware Configuration 3 Register\n\nRead-only, reset value `0x00c8_04b5`. Fields: [`R`](ghwcfg3::R)."]
pub type GHWCFG3 = crate::Reg<ghwcfg3::GHWCFG3_SPEC>;
#[doc = "User Hardware Configuration 3 Register"]
pub mod ghwcfg3;
#[doc = "User Hardware Configuration 4 Register Note Bit \\[31\\] is available only when Scatter/Gather DMA mode is enabled. When Scatter/Gather DMA mode is disabled, this field is reserved.\n\nRead-only, reset value `0xd3f0_a030`. Fields: [`R`](ghwcfg4::R)."]
pub type GHWCFG4 = crate::Reg<ghwcfg4::GHWCFG4_SPEC>;
#[doc = "User Hardware Configuration 4 Register Note Bit \\[31\\] is available only when Scatter/Gather DMA mode is enabled. When Scatter/Gather DMA mode is disabled, this field is reserved."]
pub mod ghwcfg4;
#[doc = "Global DFIFO Configuration Register\n\nRead-write, reset value `0x00c8_0100`. Fields: [`R`](gdfifocfg::R), [`W`](gdfifocfg::W)."]
pub type GDFIFOCFG = crate::Reg<gdfifocfg::GDFIFOCFG_SPEC>;
#[doc = "Global DFIFO Configuration Register"]
pub mod gdfifocfg;
#[doc = "Host Periodic Transmit FIFO Size Register This register holds the size and the memory start address of the Periodic TxFIFO. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires.\n\nRead-write, reset value `0x0100_0200`. Fields: [`R`](hptxfsiz::R), [`W`](hptxfsiz::W)."]
pub type HPTXFSIZ = crate::Reg<hptxfsiz::HPTXFSIZ_SPEC>;
#[doc = "Host Periodic Transmit FIFO Size Register This register holds the size and the memory start address of the Periodic TxFIFO. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only after PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
pub mod hptxfsiz;
#[doc = "Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0100_0200`. Fields: [`R`](dieptxf1::R), [`W`](dieptxf1::W)."]
pub type DIEPTXF1 = crate::Reg<dieptxf1::DIEPTXF1_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf1;
#[doc = "Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0100_0300`. Fields: [`R`](dieptxf2::R), [`W`](dieptxf2::W)."]
pub type DIEPTXF2 = crate::Reg<dieptxf2::DIEPTXF2_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf2;
#[doc = "Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0100_0400`. Fields: [`R`](dieptxf3::R), [`W`](dieptxf3::W)."]
pub type DIEPTXF3 = crate::Reg<dieptxf3::DIEPTXF3_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf3;
#[doc = "Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address.\n\nRead-write, reset value `0x0100_0500`. Fields: [`R`](dieptxf4::R), [`W`](dieptxf4::W)."]
pub type DIEPTXF4 = crate::Reg<dieptxf4::DIEPTXF4_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Size Register $i This register is valid only in dedicated FIFO mode (OTG_EN_DED_TX_FIFO=1). It holds the size and memory start address of IN endpoint TxFIFOs implemented in Device mode. Each FIFO holds the data for one IN endpoint. This register is repeated for instantiated IN endpoint FIFOs 1 to 15. For IN endpoint FIFO 0, use GNPTXFSIZ register for programming the size and memory start address."]
pub mod dieptxf4;
#[doc = "Host Configuration Register\n\nRead-write, reset value `0x0200`. Fields: [`R`](hcfg::R), [`W`](hcfg::W)."]
pub type HCFG = crate::Reg<hcfg::HCFG_SPEC>;
#[doc = "Host Configuration Register"]
pub mod hcfg;
#[doc = "Host Frame Interval Register\n\nRead-write, reset value `0xea60`. Fields: [`R`](hfir::R), [`W`](hfir::W)."]
pub type HFIR = crate::Reg<hfir::HFIR_SPEC>;
#[doc = "Host Frame Interval Register"]
pub mod hfir;
#[doc = "Host Frame Number/Frame Time Remaining Register This register indicates the current frame number. It also indicates the time remaining (in terms of the number of PHY clocks) in the current (micro)frame. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only when the PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires.\n\nRead-only, reset value `0x3fff`. Fields: [`R`](hfnum::R)."]
pub type HFNUM = crate::Reg<hfnum::HFNUM_SPEC>;
#[doc = "Host Frame Number/Frame Time Remaining Register This register indicates the current frame number. It also indicates the time remaining (in terms of the number of PHY clocks) in the current (micro)frame. Note: Read the reset value of this register only after the following conditions: - If IDDIG_FILTER is disabled, read only when the PHY clock is stable. - If IDDIG_FILTER is enabled, read only after the filter timer expires."]
pub mod hfnum;
#[doc = "Host Periodic Transmit FIFO/Queue Status Register\n\nRead-only, reset value `0x0008_0100`. Fields: [`R`](hptxsts::R)."]
pub type HPTXSTS = crate::Reg<hptxsts::HPTXSTS_SPEC>;
#[doc = "Host Periodic Transmit FIFO/Queue Status Register"]
pub mod hptxsts;
#[doc = "Host All Channels Interrupt Register When a significant event occurs on a channel, the Host All Channels Interrupt register interrupts the application using the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt). This is shown in the Interrupt Hierarchy figure in the databook. There is one interrupt bit per channel, up to a maximum of 16 bits. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Host Channel-n Interrupt register.\n\nRead-only, reset value `0`. Fields: [`R`](haint::R)."]
pub type HAINT = crate::Reg<haint::HAINT_SPEC>;
#[doc = "Host All Channels Interrupt Register When a significant event occurs on a channel, the Host All Channels Interrupt register interrupts the application using the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt). This is shown in the Interrupt Hierarchy figure in the databook. There is one interrupt bit per channel, up to a maximum of 16 bits. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Host Channel-n Interrupt register."]
pub mod haint;
#[doc = "Host All Channels Interrupt Mask Register The Host All Channel Interrupt Mask register works with the Host All Channel Interrupt register to interrupt the application when an event occurs on a channel. There is one interrupt mask bit per channel, up to a maximum of 16 bits.\n\nRead-write, reset value `0`. Fields: [`R`](haintmsk::R), [`W`](haintmsk::W)."]
pub type HAINTMSK = crate::Reg<haintmsk::HAINTMSK_SPEC>;
#[doc = "Host All Channels Interrupt Mask Register The Host All Channel Interrupt Mask register works with the Host All Channel Interrupt register to interrupt the application when an event occurs on a channel. There is one interrupt mask bit per channel, up to a maximum of 16 bits."]
pub mod haintmsk;
#[doc = "Host Frame List Base Address Register This register is present only in case of Scatter/Gather DMA. It is implemented as flops. This register holds the starting address of the Frame list information.\n\nRead-write, reset value `0`. Fields: [`R`](hflbaddr::R), [`W`](hflbaddr::W)."]
#[doc(alias = "HFLBAddr")]
pub type HFLBADDR = crate::Reg<hflbaddr::HFLBADDR_SPEC>;
#[doc = "Host Frame List Base Address Register This register is present only in case of Scatter/Gather DMA. It is implemented as flops. This register holds the starting address of the Frame list information."]
pub mod hflbaddr;
#[doc = "Host Port Control and Status Register This register is available only in Host mode. Currently, the OTG Host supports only one port. A single register holds USB port-related information such as USB reset, enable, suspend, resume, connect status, and test mode for each port. It is shown in the Interrupt Hierarchy figure in the databook. The R_SS_WC bits in this register can trigger an interrupt to the application through the Host Port Interrupt bit of the Core Interrupt register (GINTSTS.PrtInt). On a Port Interrupt, the application must read this register and clear the bit that caused the interrupt. For the R_SS_WC bits, the application must write a 1 to the bit to clear the interrupt.\n\nRead-write, reset value `0`. Fields: [`R`](hprt::R), [`W`](hprt::W)."]
pub type HPRT = crate::Reg<hprt::HPRT_SPEC>;
#[doc = "Host Port Control and Status Register This register is available only in Host mode. Currently, the OTG Host supports only one port. A single register holds USB port-related information such as USB reset, enable, suspend, resume, connect status, and test mode for each port. It is shown in the Interrupt Hierarchy figure in the databook. The R_SS_WC bits in this register can trigger an interrupt to the application through the Host Port Interrupt bit of the Core Interrupt register (GINTSTS.PrtInt). On a Port Interrupt, the application must read this register and clear the bit that caused the interrupt. For the R_SS_WC bits, the application must write a 1 to the bit to clear the interrupt."]
pub mod hprt;
#[doc = "Host Channel 0 Characteristics Register\n\nRead-write, reset value `0`. Fields: [`R`](hcchar0::R), [`W`](hcchar0::W)."]
pub type HCCHAR0 = crate::Reg<hcchar0::HCCHAR0_SPEC>;
#[doc = "Host Channel 0 Characteristics Register"]
pub mod hcchar0;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint0::R), [`W`](hcint0::W)."]
pub type HCINT0 = crate::Reg<hcint0::HCINT0_SPEC>;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint0;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk0::R), [`W`](hcintmsk0::W)."]
pub type HCINTMSK0 = crate::Reg<hcintmsk0::HCINTMSK0_SPEC>;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk0;
#[doc = "Host Channel 0 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz0::R), [`W`](hctsiz0::W)."]
pub type HCTSIZ0 = crate::Reg<hctsiz0::HCTSIZ0_SPEC>;
#[doc = "Host Channel 0 Transfer Size Register"]
pub mod hctsiz0;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma0::R), [`W`](hcdma0::W)."]
pub type HCDMA0 = crate::Reg<hcdma0::HCDMA0_SPEC>;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma0;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab0::R)."]
pub type HCDMAB0 = crate::Reg<hcdmab0::HCDMAB0_SPEC>;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab0;
#[doc = "Host Channel 1 Characteristics Register\n\nRead-write, reset value `0`. Fields: [`R`](hcchar1::R), [`W`](hcchar1::W)."]
pub type HCCHAR1 = crate::Reg<hcchar1::HCCHAR1_SPEC>;
#[doc = "Host Channel 1 Characteristics Register"]
pub mod hcchar1;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint1::R), [`W`](hcint1::W)."]
pub type HCINT1 = crate::Reg<hcint1::HCINT1_SPEC>;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint1;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk1::R), [`W`](hcintmsk1::W)."]
pub type HCINTMSK1 = crate::Reg<hcintmsk1::HCINTMSK1_SPEC>;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk1;
#[doc = "Host Channel 1 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz1::R), [`W`](hctsiz1::W)."]
pub type HCTSIZ1 = crate::Reg<hctsiz1::HCTSIZ1_SPEC>;
#[doc = "Host Channel 1 Transfer Size Register"]
pub mod hctsiz1;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma1::R), [`W`](hcdma1::W)."]
pub type HCDMA1 = crate::Reg<hcdma1::HCDMA1_SPEC>;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma1;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab1::R)."]
pub type HCDMAB1 = crate::Reg<hcdmab1::HCDMAB1_SPEC>;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab1;
#[doc = "Host Channel 2 Characteristics Register\n\nRead-write, reset value `0`. Fields: [`R`](hcchar2::R), [`W`](hcchar2::W)."]
pub type HCCHAR2 = crate::Reg<hcchar2::HCCHAR2_SPEC>;
#[doc = "Host Channel 2 Characteristics Register"]
pub mod hcchar2;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint2::R), [`W`](hcint2::W)."]
pub type HCINT2 = crate::Reg<hcint2::HCINT2_SPEC>;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint2;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk2::R), [`W`](hcintmsk2::W)."]
pub type HCINTMSK2 = crate::Reg<hcintmsk2::HCINTMSK2_SPEC>;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk2;
#[doc = "Host Channel 2 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz2::R), [`W`](hctsiz2::W)."]
pub type HCTSIZ2 = crate::Reg<hctsiz2::HCTSIZ2_SPEC>;
#[doc = "Host Channel 2 Transfer Size Register"]
pub mod hctsiz2;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma2::R), [`W`](hcdma2::W)."]
pub type HCDMA2 = crate::Reg<hcdma2::HCDMA2_SPEC>;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma2;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab2::R)."]
pub type HCDMAB2 = crate::Reg<hcdmab2::HCDMAB2_SPEC>;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab2;
#[doc = "Host Channel 3 Characteristics Register\n\nRead-write, reset value `0`. Fields: [`R`](hcchar3::R), [`W`](hcchar3::W)."]
pub type HCCHAR3 = crate::Reg<hcchar3::HCCHAR3_SPEC>;
#[doc = "Host Channel 3 Characteristics Register"]
pub mod hcchar3;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint3::R), [`W`](hcint3::W)."]
pub type HCINT3 = crate::Reg<hcint3::HCINT3_SPEC>;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint3;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk3::R), [`W`](hcintmsk3::W)."]
pub type HCINTMSK3 = crate::Reg<hcintmsk3::HCINTMSK3_SPEC>;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk3;
#[doc = "Host Channel 3 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz3::R), [`W`](hctsiz3::W)."]
pub type HCTSIZ3 = crate::Reg<hctsiz3::HCTSIZ3_SPEC>;
#[doc = "Host Channel 3 Transfer Size Register"]
pub mod hctsiz3;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma3::R), [`W`](hcdma3::W)."]
pub type HCDMA3 = crate::Reg<hcdma3::HCDMA3_SPEC>;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma3;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab3::R)."]
pub type HCDMAB3 = crate::Reg<hcdmab3::HCDMAB3_SPEC>;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab3;
#[doc = "Host Channel 4 Characteristics Register\n\nRead-write, reset value `0`. Fields: [`R`](hcchar4::R), [`W`](hcchar4::W)."]
pub type HCCHAR4 = crate::Reg<hcchar4::HCCHAR4_SPEC>;
#[doc = "Host Channel 4 Characteristics Register"]
pub mod hcchar4;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint4::R), [`W`](hcint4::W)."]
pub type HCINT4 = crate::Reg<hcint4::HCINT4_SPEC>;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint4;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk4::R), [`W`](hcintmsk4::W)."]
pub type HCINTMSK4 = crate::Reg<hcintmsk4::HCINTMSK4_SPEC>;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk4;
#[doc = "Host Channel 4 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz4::R), [`W`](hctsiz4::W)."]
pub type HCTSIZ4 = crate::Reg<hctsiz4::HCTSIZ4_SPEC>;
#[doc = "Host Channel 4 Transfer Size Register"]
pub mod hctsiz4;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma4::R), [`W`](hcdma4::W)."]
pub type HCDMA4 = crate::Reg<hcdma4::HCDMA4_SPEC>;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma4;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab4::R)."]
pub type HCDMAB4 = crate::Reg<hcdmab4::HCDMAB4_SPEC>;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab4;
#[doc = "Host Channel 5 Characteristics Register\n\nRead-write, reset value `0`. Fields: [`R`](hcchar5::R), [`W`](hcchar5::W)."]
pub type HCCHAR5 = crate::Reg<hcchar5::HCCHAR5_SPEC>;
#[doc = "Host Channel 5 Characteristics Register"]
pub mod hcchar5;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint5::R), [`W`](hcint5::W)."]
pub type HCINT5 = crate::Reg<hcint5::HCINT5_SPEC>;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint5;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk5::R), [`W`](hcintmsk5::W)."]
pub type HCINTMSK5 = crate::Reg<hcintmsk5::HCINTMSK5_SPEC>;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk5;
#[doc = "Host Channel 5 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz5::R), [`W`](hctsiz5::W)."]
pub type HCTSIZ5 = crate::Reg<hctsiz5::HCTSIZ5_SPEC>;
#[doc = "Host Channel 5 Transfer Size Register"]
pub mod hctsiz5;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma5::R), [`W`](hcdma5::W)."]
pub type HCDMA5 = crate::Reg<hcdma5::HCDMA5_SPEC>;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma5;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab5::R)."]
pub type HCDMAB5 = crate::Reg<hcdmab5::HCDMAB5_SPEC>;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab5;
#[doc = "Host Channel 6 Characteristics Register\n\nRead-write, reset value `0`. Fields: [`R`](hcchar6::R), [`W`](hcchar6::W)."]
pub type HCCHAR6 = crate::Reg<hcchar6::HCCHAR6_SPEC>;
#[doc = "Host Channel 6 Characteristics Register"]
pub mod hcchar6;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint6::R), [`W`](hcint6::W)."]
pub type HCINT6 = crate::Reg<hcint6::HCINT6_SPEC>;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint6;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk6::R), [`W`](hcintmsk6::W)."]
pub type HCINTMSK6 = crate::Reg<hcintmsk6::HCINTMSK6_SPEC>;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk6;
#[doc = "Host Channel 6 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz6::R), [`W`](hctsiz6::W)."]
pub type HCTSIZ6 = crate::Reg<hctsiz6::HCTSIZ6_SPEC>;
#[doc = "Host Channel 6 Transfer Size Register"]
pub mod hctsiz6;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma6::R), [`W`](hcdma6::W)."]
pub type HCDMA6 = crate::Reg<hcdma6::HCDMA6_SPEC>;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma6;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab6::R)."]
pub type HCDMAB6 = crate::Reg<hcdmab6::HCDMAB6_SPEC>;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab6;
#[doc = "Host Channel 7 Characteristics Register\n\nRead-write, reset value `0`. Fields: [`R`](hcchar7::R), [`W`](hcchar7::W)."]
pub type HCCHAR7 = crate::Reg<hcchar7::HCCHAR7_SPEC>;
#[doc = "Host Channel 7 Characteristics Register"]
pub mod hcchar7;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers.\n\nRead-write, reset value `0`. Fields: [`R`](hcint7::R), [`W`](hcint7::W)."]
pub type HCINT7 = crate::Reg<hcint7::HCINT7_SPEC>;
#[doc = "Host Channel $i Interrupt Register This register indicates the status of a channel with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the Host Channels Interrupt bit of the Core Interrupt register (GINTSTS.HChInt) is set. Before the application can read this register, it must first read the Host All Channels Interrupt (HAINT) register to get the exact channel number for the Host Channel-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the HAINT and GINTSTS registers."]
pub mod hcint7;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section.\n\nRead-write, reset value `0`. Fields: [`R`](hcintmsk7::R), [`W`](hcintmsk7::W)."]
pub type HCINTMSK7 = crate::Reg<hcintmsk7::HCINTMSK7_SPEC>;
#[doc = "Host Channel $i Interrupt Mask Register This register reflects the mask for each channel status described in the previous section."]
pub mod hcintmsk7;
#[doc = "Host Channel 7 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](hctsiz7::R), [`W`](hctsiz7::W)."]
pub type HCTSIZ7 = crate::Reg<hctsiz7::HCTSIZ7_SPEC>;
#[doc = "Host Channel 7 Transfer Size Register"]
pub mod hctsiz7;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned.\n\nRead-write, reset value `0`. Fields: [`R`](hcdma7::R), [`W`](hcdma7::W)."]
pub type HCDMA7 = crate::Reg<hcdma7::HCDMA7_SPEC>;
#[doc = "Host Channel $i DMA Address Register This register is used by the OTG host in the internal DMA mode to maintain the current buffer pointer for IN/OUT transactions. The starting DMA address must be DWORD-aligned."]
pub mod hcdma7;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address.\n\nRead-only, reset value `0`. Fields: [`R`](hcdmab7::R)."]
pub type HCDMAB7 = crate::Reg<hcdmab7::HCDMAB7_SPEC>;
#[doc = "Host Channel $i DMA Buffer Address Register This register is present only in case of Scatter/Gather DMA. It is implemented in RAM instead of flop-based implementation. This register holds the current buffer address."]
pub mod hcdmab7;
#[doc = "Device Configuration Register This register configures the core in Device mode after power-on or after certain control commands or enumeration. Do not make changes to this register after initial programming.\n\nRead-write, reset value `0x0800_0000`. Fields: [`R`](dcfg::R), [`W`](dcfg::W)."]
pub type DCFG = crate::Reg<dcfg::DCFG_SPEC>;
#[doc = "Device Configuration Register This register configures the core in Device mode after power-on or after certain control commands or enumeration. Do not make changes to this register after initial programming."]
pub mod dcfg;
#[doc = "Device Control Register\n\nRead-write, reset value `0x02`. Fields: [`R`](dctl::R), [`W`](dctl::W)."]
pub type DCTL = crate::Reg<dctl::DCTL_SPEC>;
#[doc = "Device Control Register"]
pub mod dctl;
#[doc = "Device Status Register This register indicates the status of the core with respect to USB-related events. It must be read on interrupts from Device All Interrupts (DAINT) register.\n\nRead-only, reset value `0x02`. Fields: [`R`](dsts::R)."]
pub type DSTS = crate::Reg<dsts::DSTS_SPEC>;
#[doc = "Device Status Register This register indicates the status of the core with respect to USB-related events. It must be read on interrupts from Device All Interrupts (DAINT) register."]
pub mod dsts;
#[doc = "Device IN Endpoint Common Interrupt Mask Register This register works with each of the Device IN Endpoint Interrupt (DIEPINTn) registers for all endpoints to generate an interrupt per IN endpoint. The IN endpoint interrupt for a specific status in the DIEPINTn register can be masked by writing to the corresponding bit in this register. Status bits are masked by default.\n\nRead-write, reset value `0`. Fields: [`R`](diepmsk::R), [`W`](diepmsk::W)."]
pub type DIEPMSK = crate::Reg<diepmsk::DIEPMSK_SPEC>;
#[doc = "Device IN Endpoint Common Interrupt Mask Register This register works with each of the Device IN Endpoint Interrupt (DIEPINTn) registers for all endpoints to generate an interrupt per IN endpoint. The IN endpoint interrupt for a specific status in the DIEPINTn register can be masked by writing to the corresponding bit in this register. Status bits are masked by default."]
pub mod diepmsk;
#[doc = "Device OUT Endpoint Common Interrupt Mask Register This register works with each of the Device OUT Endpoint Interrupt (DOEPINTn) registers for all endpoints to generate an interrupt per OUT endpoint. The OUT endpoint interrupt for a specific status in the DOEPINTn register can be masked by writing into the corresponding bit in this register. Status bits are masked by default.\n\nRead-write, reset value `0`. Fields: [`R`](doepmsk::R), [`W`](doepmsk::W)."]
pub type DOEPMSK = crate::Reg<doepmsk::DOEPMSK_SPEC>;
#[doc = "Device OUT Endpoint Common Interrupt Mask Register This register works with each of the Device OUT Endpoint Interrupt (DOEPINTn) registers for all endpoints to generate an interrupt per OUT endpoint. The OUT endpoint interrupt for a specific status in the DOEPINTn register can be masked by writing into the corresponding bit in this register. Status bits are masked by default."]
pub mod doepmsk;
#[doc = "Device All Endpoints Interrupt Register When a significant event occurs on an endpoint, a Device All Endpoints Interrupt register interrupts the application using the Device OUT Endpoints Interrupt bit or Device IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively). This is shown in Figure 5-2. There is one interrupt bit per endpoint, up to a maximum of 16 bits for OUT endpoints and 16 bits for IN endpoints. For a bidirectional endpoint, the corresponding IN and OUT interrupt bits are used. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Device Endpoint-n Interrupt register (DIEPINTn/DOEPINTn).\n\nRead-only, reset value `0`. Fields: [`R`](daint::R)."]
pub type DAINT = crate::Reg<daint::DAINT_SPEC>;
#[doc = "Device All Endpoints Interrupt Register When a significant event occurs on an endpoint, a Device All Endpoints Interrupt register interrupts the application using the Device OUT Endpoints Interrupt bit or Device IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively). This is shown in Figure 5-2. There is one interrupt bit per endpoint, up to a maximum of 16 bits for OUT endpoints and 16 bits for IN endpoints. For a bidirectional endpoint, the corresponding IN and OUT interrupt bits are used. Bits in this register are set and cleared when the application sets and clears bits in the corresponding Device Endpoint-n Interrupt register (DIEPINTn/DOEPINTn)."]
pub mod daint;
#[doc = "Device All Endpoints Interrupt Mask Register The Device Endpoint Interrupt Mask register works with the Device Endpoint Interrupt register to interrupt the application when an event occurs on a device endpoint. However, the Device All Endpoints Interrupt (DAINT) register bit corresponding to that interrupt is still set.\n\nRead-write, reset value `0`. Fields: [`R`](daintmsk::R), [`W`](daintmsk::W)."]
pub type DAINTMSK = crate::Reg<daintmsk::DAINTMSK_SPEC>;
#[doc = "Device All Endpoints Interrupt Mask Register The Device Endpoint Interrupt Mask register works with the Device Endpoint Interrupt register to interrupt the application when an event occurs on a device endpoint. However, the Device All Endpoints Interrupt (DAINT) register bit corresponding to that interrupt is still set."]
pub mod daintmsk;
#[doc = "Device VBUS Discharge Time Register This register specifies the VBUS discharge time after VBUS pulsing during SRP.\n\nRead-write, reset value `0x17d7`. Fields: [`R`](dvbusdis::R), [`W`](dvbusdis::W)."]
pub type DVBUSDIS = crate::Reg<dvbusdis::DVBUSDIS_SPEC>;
#[doc = "Device VBUS Discharge Time Register This register specifies the VBUS discharge time after VBUS pulsing during SRP."]
pub mod dvbusdis;
#[doc = "Device VBUS Pulsing Time Register\n\nRead-write, reset value `0x05b8`. Fields: [`R`](dvbuspulse::R), [`W`](dvbuspulse::W)."]
pub type DVBUSPULSE = crate::Reg<dvbuspulse::DVBUSPULSE_SPEC>;
#[doc = "Device VBUS Pulsing Time Register"]
pub mod dvbuspulse;
#[doc = "Device Threshold Control Register\n\nRead-write, reset value `0x0810_0020`. Fields: [`R`](dthrctl::R), [`W`](dthrctl::W)."]
pub type DTHRCTL = crate::Reg<dthrctl::DTHRCTL_SPEC>;
#[doc = "Device Threshold Control Register"]
pub mod dthrctl;
#[doc = "Device IN Endpoint FIFO Empty Interrupt Mask Register This register is valid only in Dedicated FIFO operation (OTG_EN_DED_TX_FIFO = 1). This register is used to control the IN endpoint FIFO empty interrupt generation (DIEPINTn.TxfEmp).\n\nRead-write, reset value `0`. Fields: [`R`](diepempmsk::R), [`W`](diepempmsk::W)."]
pub type DIEPEMPMSK = crate::Reg<diepempmsk::DIEPEMPMSK_SPEC>;
#[doc = "Device IN Endpoint FIFO Empty Interrupt Mask Register This register is valid only in Dedicated FIFO operation (OTG_EN_DED_TX_FIFO = 1). This register is used to control the IN endpoint FIFO empty interrupt generation (DIEPINTn.TxfEmp)."]
pub mod diepempmsk;
#[doc = "Device Control IN Endpoint 0 Control Register\n\nRead-write, reset value `0x8000`. Fields: [`R`](diepctl0::R), [`W`](diepctl0::W)."]
pub type DIEPCTL0 = crate::Reg<diepctl0::DIEPCTL0_SPEC>;
#[doc = "Device Control IN Endpoint 0 Control Register"]
pub mod diepctl0;
#[doc = "Device IN Endpoint 0 Interrupt Register This register indicates the status of an endpoint with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the OUT Endpoints Interrupt bit or IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively) is set. Before the application can read this register, it must first read the Device All Endpoints Interrupt (DAINT) register to get the exact endpoint number for the Device Endpoint-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the DAINT and GINTSTS registers\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint0::R), [`W`](diepint0::W)."]
pub type DIEPINT0 = crate::Reg<diepint0::DIEPINT0_SPEC>;
#[doc = "Device IN Endpoint 0 Interrupt Register This register indicates the status of an endpoint with respect to USB- and AHB-related events. It is shown in the Interrupt Hierarchy figure in the databook. The application must read this register when the OUT Endpoints Interrupt bit or IN Endpoints Interrupt bit of the Core Interrupt register (GINTSTS.OEPInt or GINTSTS.IEPInt, respectively) is set. Before the application can read this register, it must first read the Device All Endpoints Interrupt (DAINT) register to get the exact endpoint number for the Device Endpoint-n Interrupt register. The application must clear the appropriate bit in this register to clear the corresponding bits in the DAINT and GINTSTS registers"]
pub mod diepint0;
#[doc = "Device IN Endpoint 0 Transfer Size Register The application must modify this register before enabling endpoint 0. Once endpoint 0 is enabled using Endpoint Enable bit of the Device Control Endpoint 0 Control registers (DIEPCTL0.EPEna/DOEPCTL0.EPEna), the core modifies this register. The application can only read this register once the core has cleared the Endpoint Enable bit. Nonzero endpoints use the registers for endpoints 115. When Scatter/Gather DMA mode is enabled, this register must not be programmed by the application. If the application reads this register when Scatter/Gather DMA mode is enabled, the core returns all zeros.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz0::R), [`W`](dieptsiz0::W)."]
pub type DIEPTSIZ0 = crate::Reg<dieptsiz0::DIEPTSIZ0_SPEC>;
#[doc = "Device IN Endpoint 0 Transfer Size Register The application must modify this register before enabling endpoint 0. Once endpoint 0 is enabled using Endpoint Enable bit of the Device Control Endpoint 0 Control registers (DIEPCTL0.EPEna/DOEPCTL0.EPEna), the core modifies this register. The application can only read this register once the core has cleared the Endpoint Enable bit. Nonzero endpoints use the registers for endpoints 115. When Scatter/Gather DMA mode is enabled, this register must not be programmed by the application. If the application reads this register when Scatter/Gather DMA mode is enabled, the core returns all zeros."]
pub mod dieptsiz0;
#[doc = "Device IN Endpoint 0 DMA Address Register\n\nRead-write, reset value `0`. Fields: [`R`](diepdma0::R), [`W`](diepdma0::W)."]
pub type DIEPDMA0 = crate::Reg<diepdma0::DIEPDMA0_SPEC>;
#[doc = "Device IN Endpoint 0 DMA Address Register"]
pub mod diepdma0;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 0\n\nRead-only, reset value `0x0100`. Fields: [`R`](dtxfsts0::R)."]
pub type DTXFSTS0 = crate::Reg<dtxfsts0::DTXFSTS0_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 0"]
pub mod dtxfsts0;
#[doc = "Device IN Endpoint 16 Buffer Address Register\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab0::R)."]
pub type DIEPDMAB0 = crate::Reg<diepdmab0::DIEPDMAB0_SPEC>;
#[doc = "Device IN Endpoint 16 Buffer Address Register"]
pub mod diepdmab0;
#[doc = "Device Control IN Endpoint 1 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl1::R), [`W`](diepctl1::W)."]
pub type DIEPCTL1 = crate::Reg<diepctl1::DIEPCTL1_SPEC>;
#[doc = "Device Control IN Endpoint 1 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl1;
#[doc = "Device IN Endpoint 1 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint1::R), [`W`](diepint1::W)."]
pub type DIEPINT1 = crate::Reg<diepint1::DIEPINT1_SPEC>;
#[doc = "Device IN Endpoint 1 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint1;
#[doc = "Device IN Endpoint 1 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz1::R), [`W`](dieptsiz1::W)."]
pub type DIEPTSIZ1 = crate::Reg<dieptsiz1::DIEPTSIZ1_SPEC>;
#[doc = "Device IN Endpoint 1 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz1;
#[doc = "Device IN Endpoint 1 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma1::R), [`W`](diepdma1::W)."]
pub type DIEPDMA1 = crate::Reg<diepdma1::DIEPDMA1_SPEC>;
#[doc = "Device IN Endpoint 1 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma1;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 1 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0100`. Fields: [`R`](dtxfsts1::R)."]
pub type DTXFSTS1 = crate::Reg<dtxfsts1::DTXFSTS1_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 1 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts1;
#[doc = "Device IN Endpoint 1 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab1::R)."]
pub type DIEPDMAB1 = crate::Reg<diepdmab1::DIEPDMAB1_SPEC>;
#[doc = "Device IN Endpoint 1 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab1;
#[doc = "Device Control IN Endpoint 2 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl2::R), [`W`](diepctl2::W)."]
pub type DIEPCTL2 = crate::Reg<diepctl2::DIEPCTL2_SPEC>;
#[doc = "Device Control IN Endpoint 2 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl2;
#[doc = "Device IN Endpoint 2 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint2::R), [`W`](diepint2::W)."]
pub type DIEPINT2 = crate::Reg<diepint2::DIEPINT2_SPEC>;
#[doc = "Device IN Endpoint 2 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint2;
#[doc = "Device IN Endpoint 2 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz2::R), [`W`](dieptsiz2::W)."]
pub type DIEPTSIZ2 = crate::Reg<dieptsiz2::DIEPTSIZ2_SPEC>;
#[doc = "Device IN Endpoint 2 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz2;
#[doc = "Device IN Endpoint 2 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma2::R), [`W`](diepdma2::W)."]
pub type DIEPDMA2 = crate::Reg<diepdma2::DIEPDMA2_SPEC>;
#[doc = "Device IN Endpoint 2 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma2;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 2 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0100`. Fields: [`R`](dtxfsts2::R)."]
pub type DTXFSTS2 = crate::Reg<dtxfsts2::DTXFSTS2_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 2 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts2;
#[doc = "Device IN Endpoint 2 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab2::R)."]
pub type DIEPDMAB2 = crate::Reg<diepdmab2::DIEPDMAB2_SPEC>;
#[doc = "Device IN Endpoint 2 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab2;
#[doc = "Device Control IN Endpoint 3 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl3::R), [`W`](diepctl3::W)."]
pub type DIEPCTL3 = crate::Reg<diepctl3::DIEPCTL3_SPEC>;
#[doc = "Device Control IN Endpoint 3 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl3;
#[doc = "Device IN Endpoint 3 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint3::R), [`W`](diepint3::W)."]
pub type DIEPINT3 = crate::Reg<diepint3::DIEPINT3_SPEC>;
#[doc = "Device IN Endpoint 3 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint3;
#[doc = "Device IN Endpoint 3 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz3::R), [`W`](dieptsiz3::W)."]
pub type DIEPTSIZ3 = crate::Reg<dieptsiz3::DIEPTSIZ3_SPEC>;
#[doc = "Device IN Endpoint 3 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz3;
#[doc = "Device IN Endpoint 3 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma3::R), [`W`](diepdma3::W)."]
pub type DIEPDMA3 = crate::Reg<diepdma3::DIEPDMA3_SPEC>;
#[doc = "Device IN Endpoint 3 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma3;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 3 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0100`. Fields: [`R`](dtxfsts3::R)."]
pub type DTXFSTS3 = crate::Reg<dtxfsts3::DTXFSTS3_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 3 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts3;
#[doc = "Device IN Endpoint 3 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab3::R)."]
pub type DIEPDMAB3 = crate::Reg<diepdmab3::DIEPDMAB3_SPEC>;
#[doc = "Device IN Endpoint 3 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab3;
#[doc = "Device Control IN Endpoint 4 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl4::R), [`W`](diepctl4::W)."]
pub type DIEPCTL4 = crate::Reg<diepctl4::DIEPCTL4_SPEC>;
#[doc = "Device Control IN Endpoint 4 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl4;
#[doc = "Device IN Endpoint 4 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint4::R), [`W`](diepint4::W)."]
pub type DIEPINT4 = crate::Reg<diepint4::DIEPINT4_SPEC>;
#[doc = "Device IN Endpoint 4 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint4;
#[doc = "Device IN Endpoint 4 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz4::R), [`W`](dieptsiz4::W)."]
pub type DIEPTSIZ4 = crate::Reg<dieptsiz4::DIEPTSIZ4_SPEC>;
#[doc = "Device IN Endpoint 4 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz4;
#[doc = "Device IN Endpoint 4 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma4::R), [`W`](diepdma4::W)."]
pub type DIEPDMA4 = crate::Reg<diepdma4::DIEPDMA4_SPEC>;
#[doc = "Device IN Endpoint 4 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma4;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 4 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0100`. Fields: [`R`](dtxfsts4::R)."]
pub type DTXFSTS4 = crate::Reg<dtxfsts4::DTXFSTS4_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 4 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts4;
#[doc = "Device IN Endpoint 4 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab4::R)."]
pub type DIEPDMAB4 = crate::Reg<diepdmab4::DIEPDMAB4_SPEC>;
#[doc = "Device IN Endpoint 4 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab4;
#[doc = "Device Control IN Endpoint 5 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl5::R), [`W`](diepctl5::W)."]
pub type DIEPCTL5 = crate::Reg<diepctl5::DIEPCTL5_SPEC>;
#[doc = "Device Control IN Endpoint 5 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl5;
#[doc = "Device IN Endpoint 5 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint5::R), [`W`](diepint5::W)."]
pub type DIEPINT5 = crate::Reg<diepint5::DIEPINT5_SPEC>;
#[doc = "Device IN Endpoint 5 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint5;
#[doc = "Device IN Endpoint 5 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz5::R), [`W`](dieptsiz5::W)."]
pub type DIEPTSIZ5 = crate::Reg<dieptsiz5::DIEPTSIZ5_SPEC>;
#[doc = "Device IN Endpoint 5 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz5;
#[doc = "Device IN Endpoint 5 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma5::R), [`W`](diepdma5::W)."]
pub type DIEPDMA5 = crate::Reg<diepdma5::DIEPDMA5_SPEC>;
#[doc = "Device IN Endpoint 5 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma5;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 5 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0100`. Fields: [`R`](dtxfsts5::R)."]
pub type DTXFSTS5 = crate::Reg<dtxfsts5::DTXFSTS5_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 5 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts5;
#[doc = "Device IN Endpoint 5 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab5::R)."]
pub type DIEPDMAB5 = crate::Reg<diepdmab5::DIEPDMAB5_SPEC>;
#[doc = "Device IN Endpoint 5 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab5;
#[doc = "Device Control IN Endpoint 6 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepctl6::R), [`W`](diepctl6::W)."]
pub type DIEPCTL6 = crate::Reg<diepctl6::DIEPCTL6_SPEC>;
#[doc = "Device Control IN Endpoint 6 Control Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepctl6;
#[doc = "Device IN Endpoint 6 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0x80`. Fields: [`R`](diepint6::R), [`W`](diepint6::W)."]
pub type DIEPINT6 = crate::Reg<diepint6::DIEPINT6_SPEC>;
#[doc = "Device IN Endpoint 6 Interrupt Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepint6;
#[doc = "Device IN Endpoint 6 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](dieptsiz6::R), [`W`](dieptsiz6::W)."]
pub type DIEPTSIZ6 = crate::Reg<dieptsiz6::DIEPTSIZ6_SPEC>;
#[doc = "Device IN Endpoint 6 Transfer Size Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dieptsiz6;
#[doc = "Device IN Endpoint 6 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-write, reset value `0`. Fields: [`R`](diepdma6::R), [`W`](diepdma6::W)."]
pub type DIEPDMA6 = crate::Reg<diepdma6::DIEPDMA6_SPEC>;
#[doc = "Device IN Endpoint 6 DMA Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdma6;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 6 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0x0100`. Fields: [`R`](dtxfsts6::R)."]
pub type DTXFSTS6 = crate::Reg<dtxfsts6::DTXFSTS6_SPEC>;
#[doc = "Device IN Endpoint Transmit FIFO Status Register 6 Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod dtxfsts6;
#[doc = "Device IN Endpoint 6 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint.\n\nRead-only, reset value `0`. Fields: [`R`](diepdmab6::R)."]
pub type DIEPDMAB6 = crate::Reg<diepdmab6::DIEPDMAB6_SPEC>;
#[doc = "Device IN Endpoint 6 Buffer Address Register Note: This register exists for an endpoint i if the OTG_EP_DIR_i parameter is 0 or 1 for that endpoint."]
pub mod diepdmab6;
#[doc = "Device Control OUT Endpoint 0 Control Register\n\nRead-write, reset value `0x8000`. Fields: [`R`](doepctl0::R), [`W`](doepctl0::W)."]
pub type DOEPCTL0 = crate::Reg<doepctl0::DOEPCTL0_SPEC>;
#[doc = "Device Control OUT Endpoint 0 Control Register"]
pub mod doepctl0;
#[doc = "Device OUT Endpoint 0 Interrupt Register\n\nRead-write, reset value `0`. Fields: [`R`](doepint0::R), [`W`](doepint0::W)."]
pub type DOEPINT0 = crate::Reg<doepint0::DOEPINT0_SPEC>;
#[doc = "Device OUT Endpoint 0 Interrupt Register"]
pub mod doepint0;
#[doc = "Device OUT Endpoint 0 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz0::R), [`W`](doeptsiz0::W)."]
pub type DOEPTSIZ0 = crate::Reg<doeptsiz0::DOEPTSIZ0_SPEC>;
#[doc = "Device OUT Endpoint 0 Transfer Size Register"]
pub mod doeptsiz0;
#[doc = "Device OUT Endpoint 0 DMA Address Register\n\nRead-write, reset value `0`. Fields: [`R`](doepdma0::R), [`W`](doepdma0::W)."]
pub type DOEPDMA0 = crate::Reg<doepdma0::DOEPDMA0_SPEC>;
#[doc = "Device OUT Endpoint 0 DMA Address Register"]
pub mod doepdma0;
#[doc = "Device OUT Endpoint 16 Buffer Address Register\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab0::R)."]
pub type DOEPDMAB0 = crate::Reg<doepdmab0::DOEPDMAB0_SPEC>;
#[doc = "Device OUT Endpoint 16 Buffer Address Register"]
pub mod doepdmab0;
#[doc = "Device Control OUT Endpoint 1 Control Register\n\nRead-write, reset value `0`. Fields: [`R`](doepctl1::R), [`W`](doepctl1::W)."]
pub type DOEPCTL1 = crate::Reg<doepctl1::DOEPCTL1_SPEC>;
#[doc = "Device Control OUT Endpoint 1 Control Register"]
pub mod doepctl1;
#[doc = "Device OUT Endpoint 1 Interrupt Register\n\nRead-write, reset value `0`. Fields: [`R`](doepint1::R), [`W`](doepint1::W)."]
pub type DOEPINT1 = crate::Reg<doepint1::DOEPINT1_SPEC>;
#[doc = "Device OUT Endpoint 1 Interrupt Register"]
pub mod doepint1;
#[doc = "Device OUT Endpoint 1 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz1::R), [`W`](doeptsiz1::W)."]
pub type DOEPTSIZ1 = crate::Reg<doeptsiz1::DOEPTSIZ1_SPEC>;
#[doc = "Device OUT Endpoint 1 Transfer Size Register"]
pub mod doeptsiz1;
#[doc = "Device OUT Endpoint 1 DMA Address Register\n\nRead-write, reset value `0`. Fields: [`R`](doepdma1::R), [`W`](doepdma1::W)."]
pub type DOEPDMA1 = crate::Reg<doepdma1::DOEPDMA1_SPEC>;
#[doc = "Device OUT Endpoint 1 DMA Address Register"]
pub mod doepdma1;
#[doc = "Device OUT Endpoint 1 Buffer Address Register\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab1::R)."]
pub type DOEPDMAB1 = crate::Reg<doepdmab1::DOEPDMAB1_SPEC>;
#[doc = "Device OUT Endpoint 1 Buffer Address Register"]
pub mod doepdmab1;
#[doc = "Device Control OUT Endpoint 2 Control Register\n\nRead-write, reset value `0`. Fields: [`R`](doepctl2::R), [`W`](doepctl2::W)."]
pub type DOEPCTL2 = crate::Reg<doepctl2::DOEPCTL2_SPEC>;
#[doc = "Device Control OUT Endpoint 2 Control Register"]
pub mod doepctl2;
#[doc = "Device OUT Endpoint 2 Interrupt Register\n\nRead-write, reset value `0`. Fields: [`R`](doepint2::R), [`W`](doepint2::W)."]
pub type DOEPINT2 = crate::Reg<doepint2::DOEPINT2_SPEC>;
#[doc = "Device OUT Endpoint 2 Interrupt Register"]
pub mod doepint2;
#[doc = "Device OUT Endpoint 2 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz2::R), [`W`](doeptsiz2::W)."]
pub type DOEPTSIZ2 = crate::Reg<doeptsiz2::DOEPTSIZ2_SPEC>;
#[doc = "Device OUT Endpoint 2 Transfer Size Register"]
pub mod doeptsiz2;
#[doc = "Device OUT Endpoint 2 DMA Address Register\n\nRead-write, reset value `0`. Fields: [`R`](doepdma2::R), [`W`](doepdma2::W)."]
pub type DOEPDMA2 = crate::Reg<doepdma2::DOEPDMA2_SPEC>;
#[doc = "Device OUT Endpoint 2 DMA Address Register"]
pub mod doepdma2;
#[doc = "Device OUT Endpoint 2 Buffer Address Register\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab2::R)."]
pub type DOEPDMAB2 = crate::Reg<doepdmab2::DOEPDMAB2_SPEC>;
#[doc = "Device OUT Endpoint 2 Buffer Address Register"]
pub mod doepdmab2;
#[doc = "Device Control OUT Endpoint 3 Control Register\n\nRead-write, reset value `0`. Fields: [`R`](doepctl3::R), [`W`](doepctl3::W)."]
pub type DOEPCTL3 = crate::Reg<doepctl3::DOEPCTL3_SPEC>;
#[doc = "Device Control OUT Endpoint 3 Control Register"]
pub mod doepctl3;
#[doc = "Device OUT Endpoint 3 Interrupt Register\n\nRead-write, reset value `0`. Fields: [`R`](doepint3::R), [`W`](doepint3::W)."]
pub type DOEPINT3 = crate::Reg<doepint3::DOEPINT3_SPEC>;
#[doc = "Device OUT Endpoint 3 Interrupt Register"]
pub mod doepint3;
#[doc = "Device OUT Endpoint 3 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz3::R), [`W`](doeptsiz3::W)."]
pub type DOEPTSIZ3 = crate::Reg<doeptsiz3::DOEPTSIZ3_SPEC>;
#[doc = "Device OUT Endpoint 3 Transfer Size Register"]
pub mod doeptsiz3;
#[doc = "Device OUT Endpoint 3 DMA Address Register\n\nRead-write, reset value `0`. Fields: [`R`](doepdma3::R), [`W`](doepdma3::W)."]
pub type DOEPDMA3 = crate::Reg<doepdma3::DOEPDMA3_SPEC>;
#[doc = "Device OUT Endpoint 3 DMA Address Register"]
pub mod doepdma3;
#[doc = "Device OUT Endpoint 3 Buffer Address Register\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab3::R)."]
pub type DOEPDMAB3 = crate::Reg<doepdmab3::DOEPDMAB3_SPEC>;
#[doc = "Device OUT Endpoint 3 Buffer Address Register"]
pub mod doepdmab3;
#[doc = "Device Control OUT Endpoint 4 Control Register\n\nRead-write, reset value `0`. Fields: [`R`](doepctl4::R), [`W`](doepctl4::W)."]
pub type DOEPCTL4 = crate::Reg<doepctl4::DOEPCTL4_SPEC>;
#[doc = "Device Control OUT Endpoint 4 Control Register"]
pub mod doepctl4;
#[doc = "Device OUT Endpoint 4 Interrupt Register\n\nRead-write, reset value `0`. Fields: [`R`](doepint4::R), [`W`](doepint4::W)."]
pub type DOEPINT4 = crate::Reg<doepint4::DOEPINT4_SPEC>;
#[doc = "Device OUT Endpoint 4 Interrupt Register"]
pub mod doepint4;
#[doc = "Device OUT Endpoint 4 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz4::R), [`W`](doeptsiz4::W)."]
pub type DOEPTSIZ4 = crate::Reg<doeptsiz4::DOEPTSIZ4_SPEC>;
#[doc = "Device OUT Endpoint 4 Transfer Size Register"]
pub mod doeptsiz4;
#[doc = "Device OUT Endpoint 4 DMA Address Register\n\nRead-write, reset value `0`. Fields: [`R`](doepdma4::R), [`W`](doepdma4::W)."]
pub type DOEPDMA4 = crate::Reg<doepdma4::DOEPDMA4_SPEC>;
#[doc = "Device OUT Endpoint 4 DMA Address Register"]
pub mod doepdma4;
#[doc = "Device OUT Endpoint 4 Buffer Address Register\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab4::R)."]
pub type DOEPDMAB4 = crate::Reg<doepdmab4::DOEPDMAB4_SPEC>;
#[doc = "Device OUT Endpoint 4 Buffer Address Register"]
pub mod doepdmab4;
#[doc = "Device Control OUT Endpoint 5 Control Register\n\nRead-write, reset value `0`. Fields: [`R`](doepctl5::R), [`W`](doepctl5::W)."]
pub type DOEPCTL5 = crate::Reg<doepctl5::DOEPCTL5_SPEC>;
#[doc = "Device Control OUT Endpoint 5 Control Register"]
pub mod doepctl5;
#[doc = "Device OUT Endpoint 5 Interrupt Register\n\nRead-write, reset value `0`. Fields: [`R`](doepint5::R), [`W`](doepint5::W)."]
pub type DOEPINT5 = crate::Reg<doepint5::DOEPINT5_SPEC>;
#[doc = "Device OUT Endpoint 5 Interrupt Register"]
pub mod doepint5;
#[doc = "Device OUT Endpoint 5 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz5::R), [`W`](doeptsiz5::W)."]
pub type DOEPTSIZ5 = crate::Reg<doeptsiz5::DOEPTSIZ5_SPEC>;
#[doc = "Device OUT Endpoint 5 Transfer Size Register"]
pub mod doeptsiz5;
#[doc = "Device OUT Endpoint 5 DMA Address Register\n\nRead-write, reset value `0`. Fields: [`R`](doepdma5::R), [`W`](doepdma5::W)."]
pub type DOEPDMA5 = crate::Reg<doepdma5::DOEPDMA5_SPEC>;
#[doc = "Device OUT Endpoint 5 DMA Address Register"]
pub mod doepdma5;
#[doc = "Device OUT Endpoint 5 Buffer Address Register\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab5::R)."]
pub type DOEPDMAB5 = crate::Reg<doepdmab5::DOEPDMAB5_SPEC>;
#[doc = "Device OUT Endpoint 5 Buffer Address Register"]
pub mod doepdmab5;
#[doc = "Device Control OUT Endpoint 6 Control Register\n\nRead-write, reset value `0`. Fields: [`R`](doepctl6::R), [`W`](doepctl6::W)."]
pub type DOEPCTL6 = crate::Reg<doepctl6::DOEPCTL6_SPEC>;
#[doc = "Device Control OUT Endpoint 6 Control Register"]
pub mod doepctl6;
#[doc = "Device OUT Endpoint 6 Interrupt Register\n\nRead-write, reset value `0`. Fields: [`R`](doepint6::R), [`W`](doepint6::W)."]
pub type DOEPINT6 = crate::Reg<doepint6::DOEPINT6_SPEC>;
#[doc = "Device OUT Endpoint 6 Interrupt Register"]
pub mod doepint6;
#[doc = "Device OUT Endpoint 6 Transfer Size Register\n\nRead-write, reset value `0`. Fields: [`R`](doeptsiz6::R), [`W`](doeptsiz6::W)."]
pub type DOEPTSIZ6 = crate::Reg<doeptsiz6::DOEPTSIZ6_SPEC>;
#[doc = "Device OUT Endpoint 6 Transfer Size Register"]
pub mod doeptsiz6;
#[doc = "Device OUT Endpoint 6 DMA Address Register\n\nRead-write, reset value `0`. Fields: [`R`](doepdma6::R), [`W`](doepdma6::W)."]
pub type DOEPDMA6 = crate::Reg<doepdma6::DOEPDMA6_SPEC>;
#[doc = "Device OUT Endpoint 6 DMA Address Register"]
pub mod doepdma6;
#[doc = "Device OUT Endpoint 6 Buffer Address Register\n\nRead-only, reset value `0`. Fields: [`R`](doepdmab6::R)."]
pub type DOEPDMAB6 = crate::Reg<doepdmab6::DOEPDMAB6_SPEC>;
#[doc = "Device OUT Endpoint 6 Buffer Address Register"]
pub mod doepdmab6;
#[doc = "Power and Clock Gating Control Register\n\nRead-write, reset value `0`. Fields: [`R`](pcgcctl::R), [`W`](pcgcctl::W)."]
pub type PCGCCTL = crate::Reg<pcgcctl::PCGCCTL_SPEC>;
#[doc = "Power and Clock Gating Control Register"]
pub mod pcgcctl;
